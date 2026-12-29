//! Updates in a build without the feature `updater`: the system's package manager installs them, so
//! nothing is asked for and Check for Updates says who does it, as a managed install's does.

use craft::ui::dialog::DialogHost;

use crate::SlideApp;

const PACKAGE_UPDATES: &str = "DeckCraft is updated by your system's package manager";

#[derive(Default)]
pub(crate) struct Runtime;

pub(crate) fn enable(_: &mut SlideApp) {}

/// Help > Check for Updates…: says how this install is updated.
pub(crate) fn request_check(_: &mut SlideApp) -> Result<(), String> {
    Err(PACKAGE_UPDATES.to_owned())
}

pub(crate) fn start_pending_update(_: &mut SlideApp) {}

pub(crate) fn tick(_: &mut SlideApp, _: &egui::Context) {}

pub(crate) fn run(_: &mut SlideApp, _: &egui::Context, _: &mut DialogHost) {}

pub(crate) fn offer(_: &mut SlideApp, _: &str) -> Result<(), String> {
    Err(PACKAGE_UPDATES.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_check_says_who_updates_the_program() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::new(), crate::Services::default());
        assert_eq!(h.state_mut().run("app.checkUpdates", serde_json::json!({})).unwrap_err(), super::PACKAGE_UPDATES);
    }
}
