//! Adding an app of one's own to the list, and taking it off again: the Add app button, its
//! dialog, and the question before an app leaves the list.
//!
//! Only an app the person added can be removed. One of the catalog's is hidden instead
//! ([`LauncherUi::toggle_hidden`]), since the catalog would list it again.

use egui::{RichText, Ui, vec2};
use sciencecraft_launcher_core::protocol::Command;

use crate::app::{Dialog, LauncherUi};
use crate::i18n::fmt;
use crate::theme::Tokens;
use crate::widgets::{self, Kind};

/// What the Add app dialog holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AddApp {
    repo: String,
    /// Being looked up on GitHub.
    busy: bool,
    error: Option<String>,
    /// The field has been given the keyboard focus the dialog opens with.
    focused: bool,
}

impl LauncherUi {
    pub(crate) fn add_app_button(&mut self, ui: &mut Ui) {
        if self.caps.manage_apps && widgets::button(ui, tl!("Add app…"), Kind::Secondary, 0.0).clicked() {
            self.dialog = Some(Dialog::AddApp(AddApp::default()));
        }
    }

    /// Asks for a repository and adds the app it publishes. It stays open with the reason when
    /// that fails, and closes once the app is in the list ([`Self::on_app_added`]).
    pub(crate) fn add_app_dialog(&mut self, ui: &mut Ui, add: &mut AddApp) -> bool {
        let t = Tokens::get(ui.ctx());
        ui.set_width(480.0f32.min(ui.ctx().content_rect().width() - 80.0));
        Self::title(ui, None, tl!("Add an app"), "");
        let label = ui.label(tl!("GitHub repository"));
        let field = ui
            .add_enabled(
                !add.busy,
                egui::TextEdit::singleline(&mut add.repo).id_salt("add_app_repo").hint_text("https://github.com/…").desired_width(f32::INFINITY),
            )
            .labelled_by(label.id);
        if !add.focused {
            field.request_focus();
            add.focused = true;
        }
        if field.changed() {
            add.error = None;
        }
        let (note, color) = match &add.error {
            Some(error) => (crate::i18n::msg(error), t.bad),
            None if add.busy => (tl!("Looking it up on GitHub…").into(), t.muted),
            None => (tl!("The app's public repository. Its latest release must have files to install.").into(), t.muted),
        };
        let status = ui.add(egui::Label::new(RichText::new(note).color(color)).wrap());
        ui.ctx().accesskit_node_builder(status.id, |node| node.set_live(egui::accesskit::Live::Polite));
        ui.add_space(10.0);
        ui.add(
            egui::Label::new(
                RichText::new(tl!("ScienceCraft does not check or review apps you add. Only add an app if you trust its publisher."))
                    .color(t.ink_strong),
            )
            .wrap(),
        );
        ui.add_space(14.0);
        let mut close = false;
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !add.busy && !add.repo.trim().is_empty();
        if entered && !ready {
            // Enter gives the focus up; with nothing to add, the person goes on typing.
            field.request_focus();
        }
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clicked = ui.add_enabled_ui(ready, |ui| widgets::button(ui, tl!("Add"), Kind::Primary, 90.0)).inner.clicked();
                if ready && (clicked || entered) {
                    add.busy = true;
                    add.error = None;
                    let section = self.page.section().unwrap_or("science").to_string();
                    self.act_command(Command::AddApp { repo: add.repo.trim().to_string(), section });
                }
                close = widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0).clicked();
            });
        });
        close
    }

    pub(crate) fn on_app_added(&mut self, result: Result<String, String>) {
        match (result, &mut self.dialog) {
            (Err(why), Some(Dialog::AddApp(add))) if add.busy => {
                add.busy = false;
                add.focused = false;
                add.error = Some(why);
            }
            (Err(why), _) => self.on_notice(Err(why)),
            (Ok(name), dialog) => {
                if matches!(dialog, Some(Dialog::AddApp(add)) if add.busy) {
                    *dialog = None;
                }
                self.on_notice(Ok(format!("{name} added to the list")));
            }
        }
    }

    pub(crate) fn remove_app_dialog(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(name) = self.entry(id).map(|entry| entry.app.name) else { return true };
        let t = Tokens::get(ui.ctx());
        ui.set_width(440.0f32.min(ui.ctx().content_rect().width() - 80.0));
        Self::title(ui, crate::icons::app(id), &fmt(tl!("Remove {name} from the list?"), &[("name", name)]), "");
        ui.add(
            egui::Label::new(
                RichText::new(tl!("If it is installed, it stays installed, but ScienceCraft no longer updates it. You can add it again later."))
                    .color(t.muted),
            )
            .wrap(),
        );
        ui.add_space(20.0);
        let mut close = false;
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, tl!("Remove"), Kind::Danger, 110.0).clicked() {
                self.act_command(Command::RemoveApp { app: id.to_string() });
                close = true;
            }
            close |= widgets::button(ui, tl!("Cancel"), Kind::Secondary, 90.0).clicked();
        });
        close
    }
}
