//! The tray (menu bar) icon: show the window, check for updates, quit.

use sciencecraft_launcher_ui_egui::i18n;

use std::sync::mpsc::{Receiver, Sender, channel};

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Toggle,
    Show,
    Check,
    Open(&'static str),
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    show: MenuId,
    check: MenuId,
    quit: MenuId,
    rx: Receiver<TrayAction>,
    tooltip: String,
    language: String,
    labels: Vec<(MenuItem, &'static str)>,
}

fn load_icon() -> Result<tray_icon::Icon, String> {
    // ScienceCraft's placeholder "S" mark (docs/brand/README.md). macOS tints the black mark to
    // the menu bar's colours as a template image; elsewhere the teal tile is shown as drawn.
    let bytes: &[u8] = if cfg!(target_os = "macos") {
        include_bytes!("../../../docs/brand/sciencecraft-mark-black-44.png")
    } else {
        include_bytes!("../../../docs/brand/sciencecraft-mark-64.png")
    };
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = img.dimensions();
    tray_icon::Icon::from_rgba(img.into_raw(), w, h).map_err(|e| e.to_string())
}

/// Names the icon for Linux and the BSDs. tray-icon's default id is "<pid>-<n>" and the title is
/// empty, and StatusNotifierItem hosts (KDE, GNOME's AppIndicator extension) fall back to the id
/// when there is no title, so the tray showed a number like "61965-1" instead of the app name.
/// Windows and macOS keep tray-icon's defaults: there the title is drawn next to the icon (macOS)
/// or unsupported (Windows), and the id never reaches the user.
fn identity(builder: TrayIconBuilder) -> TrayIconBuilder {
    if cfg!(any(target_os = "macos", target_os = "windows")) { builder } else { builder.with_id("sciencecraft-launcher").with_title("ScienceCraft") }
}

impl Tray {
    /// Creates the tray icon. `wake` repaints the UI so it sees the action, even when hidden.
    /// `on_quit` runs when Quit is picked, before the UI can see it: the UI may never get to.
    pub fn new(wake: impl Fn() + Send + Sync + Clone + 'static, on_quit: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let show = MenuItem::new(i18n::t("Show ScienceCraft"), true, None);
        let check = MenuItem::new(i18n::t("Check for Updates"), true, None);
        use sciencecraft_launcher_core::catalog::{DISCORD_URL, GITHUB_URL, WEBSITE_URL};
        // A link without an address (ScienceCraft has no website, repository or Discord yet) gets no item.
        // TODO: "Visit getartcraft.com" needs a ScienceCraft label before WEBSITE_URL is set.
        let website = WEBSITE_URL.map(|url| (MenuItem::new(i18n::t("Visit getartcraft.com"), true, None), url));
        let github = GITHUB_URL.map(|url| (MenuItem::new(i18n::t("ScienceCraft on GitHub"), true, None), url));
        let discord = DISCORD_URL.map(|_| MenuItem::new(i18n::t("Join the ScienceCraft Discord"), true, None));
        let quit = MenuItem::new(i18n::t("Quit ScienceCraft"), true, None);
        let menu = Menu::new();
        let separator = PredefinedMenuItem::separator();
        let separator2 = PredefinedMenuItem::separator();
        let mut items: Vec<&dyn tray_icon::menu::IsMenuItem> = vec![&show, &check];
        let community: Vec<&dyn tray_icon::menu::IsMenuItem> =
            [website.as_ref().map(|(item, _)| item), github.as_ref().map(|(item, _)| item), discord.as_ref()]
                .into_iter()
                .flatten()
                .map(|item| item as &dyn tray_icon::menu::IsMenuItem)
                .collect();
        if !community.is_empty() {
            items.push(&separator);
            items.extend(community);
        }
        items.extend([&separator2 as &dyn tray_icon::menu::IsMenuItem, &quit]);
        menu.append_items(&items).map_err(|e| e.to_string())?;
        let links: Vec<(MenuId, &'static str)> = [&website, &github].into_iter().flatten().map(|(item, url)| (item.id().clone(), *url)).collect();
        let discord_id = discord.as_ref().map(|item| item.id().clone());
        let image = load_icon()?;
        let builder = identity(TrayIconBuilder::new()).with_menu(Box::new(menu));
        // macOS draws the icon as a template image (recoloured for light and dark menu bars).
        #[cfg(target_os = "macos")]
        let builder = builder.with_icon_templated(image);
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(image);
        let icon = builder.with_menu_on_left_click(cfg!(target_os = "macos")).with_tooltip("ScienceCraft").build().map_err(|e| e.to_string())?;
        let (tx, rx): (Sender<TrayAction>, Receiver<TrayAction>) = channel();
        let (show_id, check_id, quit_id) = (show.id().clone(), check.id().clone(), quit.id().clone());
        {
            let tx = tx.clone();
            let wake = wake.clone();
            let ids = (show_id.clone(), check_id.clone(), quit_id.clone(), discord_id);
            let handler = move |e: MenuEvent| {
                let action = if e.id == ids.0 {
                    TrayAction::Show
                } else if e.id == ids.1 {
                    TrayAction::Check
                } else if e.id == ids.2 {
                    TrayAction::Quit
                } else if ids.3.as_ref() == Some(&e.id)
                    && let Some(url) = sciencecraft_launcher_native::process::discord_url()
                {
                    TrayAction::Open(url)
                } else if let Some((_, url)) = links.iter().find(|(id, _)| *id == e.id) {
                    TrayAction::Open(url)
                } else {
                    return;
                };
                if matches!(action, TrayAction::Quit) {
                    on_quit();
                }
                let _ = tx.send(action);
                wake();
            };
            // tray-icon 0.29 takes a shared handler; the 0.26 that Linux and the BSDs use takes the closure.
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            let handler = std::sync::Arc::new(handler);
            MenuEvent::set_event_handler(Some(handler));
        }
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                let _ = tx.send(TrayAction::Toggle);
                wake();
            }
        }));
        let mut labels = vec![(show, "Show ScienceCraft"), (check, "Check for Updates")];
        labels.extend(website.map(|(item, _)| (item, "Visit getartcraft.com")));
        labels.extend(github.map(|(item, _)| (item, "ScienceCraft on GitHub")));
        labels.extend(discord.map(|item| (item, "Join the ScienceCraft Discord")));
        labels.push((quit, "Quit ScienceCraft"));
        Ok(Self { icon, show: show_id, check: check_id, quit: quit_id, rx, tooltip: String::new(), language: String::new(), labels })
    }

    pub fn actions(&self) -> Vec<TrayAction> {
        self.rx.try_iter().collect()
    }

    /// Shows or hides the menu-bar icon to match the macOS window lifecycle.
    #[cfg(target_os = "macos")]
    pub fn set_visible(&self, visible: bool) -> Result<(), String> {
        self.icon.set_visible(visible).map_err(|e| e.to_string())
    }

    pub fn set_updates(&mut self, count: usize) {
        let lang = i18n::current();
        if self.language != lang.code() {
            for (item, source) in &self.labels {
                item.set_text(i18n::tr(lang, source));
            }
            self.language = lang.code().to_string();
        }
        let tip = if count == 0 {
            "ScienceCraft".to_string()
        } else {
            i18n::trn(lang, count as u64, "ScienceCraft · {n} update available", "ScienceCraft · {n} updates available")
        };
        if tip != self.tooltip {
            let _ = self.icon.set_tooltip(Some(&tip));
            self.tooltip = tip;
        }
    }

    #[allow(dead_code)]
    pub fn ids(&self) -> (&MenuId, &MenuId, &MenuId) {
        (&self.show, &self.check, &self.quit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_tray_has_a_stable_id_not_the_process_id() {
        let id = identity(TrayIconBuilder::new()).id().clone();
        let pid = std::process::id().to_string();
        if cfg!(any(target_os = "macos", target_os = "windows")) {
            // Left as tray-icon picks it there: "<pid>-<n>".
            assert!(id.as_ref().starts_with(&pid), "{id:?}");
        } else {
            assert_eq!(id.as_ref(), "sciencecraft-launcher");
        }
    }
}
