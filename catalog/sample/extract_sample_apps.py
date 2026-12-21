"""Writes catalog/sample/extra-apps.toml, the tests' sample apps, from a copy of the ArtCraft catalog.

    curl -sfL https://getartcraft.com/launcher-catalog.toml -o artcraft-catalog.toml
    python -I catalog/sample/extract_sample_apps.py artcraft-catalog.toml
    python -I catalog/tools/build_catalog.py --sample

It keeps only facts the tests rely on: each app's install identities (ids, repositories, bundle
ids, publishers, signing teams), tagline and picture list; PhotonCraft's and PetriCraft's headline and
the PetriCraft feature a test looks for; and PhotonCraft's release rows. Every other text is ours,
including a long sample page for PhotonCraft so the tests can scroll it.
"""

import json
import sys
import tomllib

KEYS = ["id", "name", "tagline", "kind", "repo", "former_repo", "former_ids", "former_names", "former_bundles", "bundle", "publisher",
        "msi_publisher", "site", "mac_team", "mac_bundle_name", "color", "ink_light", "ink_dark", "desktop_categories", "startup_wm_class"]
REAL_HEADLINES = {"photoncraft", "petricraft"}
# The feed treats a future time as just now, so these rows never go stale in the tests.
FUTURE = "2099-01-01T00:00:00Z"
LONG_ABOUT = "\n\n".join([
    "PhotonCraft stands in for a real app in the launcher's tests. Its page is long on purpose, so the tests can scroll it, fold its header into a bar and bring the header back.",
    "This second paragraph is sample text too. It gives the page the height of a real product page, with room for the pictures, the features and the release notes below them.",
    "A third paragraph, so that even a tall window has something to scroll past before the features begin.",
])
HEADER = """# Sample apps for tests only, written by extract_sample_apps.py: the install identities (ids,
# repositories, bundle ids, publishers, signing teams), taglines and picture lists of the ArtCraft
# Craft Apps and community apps that the launcher's tests use as examples, as the ArtCraft catalog
# lists them, and PhotonCraft's release rows. Every other text is ours. Never shipped: only the
# `sample-apps` feature, which tests turn on, builds this list (see README.md here).
#
# generated_at and reconciled_at are far in the future on purpose: the feed treats a future time
# as just now, so the sample release rows never go stale.
"""


def main() -> None:
    catalog = tomllib.load(open(sys.argv[1], "rb"))
    q = json.dumps
    out = [HEADER, f"generated_at = {q(FUTURE)}", ""]
    for a in catalog["apps"]:
        if a["id"] == "solidcraft":  # a real ScienceCraft app, from ../apps.toml
            continue
        out.append("[[apps]]")
        out += [f"{k} = {q(a[k])}" for k in KEYS if a.get(k) is not None]
        d = a["details"]
        about = LONG_ABOUT if a["id"] == "photoncraft" else a["name"] + " stands in for a real app in the launcher's tests."
        out += ["", "[apps.details]",
                f"headline = {q(d['headline'] if a['id'] in REAL_HEADLINES else 'Sample app for tests.')}",
                f"about = {q(about)}",
                f"platforms = {q(d['platforms'])}"]
        features = [f for f in d.get("features", []) if "Search as you type" in f["title"] + f["text"]]
        if a["id"] == "photoncraft":
            features = [{"title": f"Sample feature {n}", "text": f"Sample text for the {n} of eight features on PhotonCraft's long test page."}
                        for n in ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"]]
        features = features or [{"title": "Sample feature", "text": f"A sample feature of {a['name']}."}]
        for f in features:
            out += ["[[apps.details.features]]", f"title = {q(f['title'])}", f"text = {q(f['text'])}"]
        for s in d.get("shots", []):
            out += ["[[apps.details.shots]]", f"key = {q(s['key'])}", f"caption = {q(s['caption'])}", f"url = {q(s['url'])}"]
        if a["id"] == "photoncraft":
            for channel, row in a["releases"].items():
                out.append(f"[apps.releases.{channel}]")
                for k, v in row.items():
                    if k != "assets":
                        out.append(f"{k} = {q(FUTURE if k == 'reconciled_at' else v)}")
                for asset in row.get("assets", []):
                    out += [f"[[apps.releases.{channel}.assets]]"] + [f"{k} = {q(v)}" for k, v in asset.items()]
        out.append("")
    with open("catalog/sample/extra-apps.toml", "w", encoding="utf-8") as f:
        f.write("\n".join(out))


if __name__ == "__main__":
    main()
