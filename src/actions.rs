//! Things the user can ask for that may need a confirmation first.
use crate::app::{App, Tab};
use crate::install;
use crate::office::{self, Action as OfficeAction, Mode as OfficeMode};
use crate::system;
use crate::tweaks;

#[derive(Clone, Copy, PartialEq)]
pub enum ConfirmKind {
    Install,
    Tweaks { undo: bool },
    Remove,
    Restore,
    Maintenance(usize),
    Office(OfficeAction),
}

impl App {
    /// Runs the action right away or asks first (Settings -> confirm before actions).
    pub fn request(&mut self, k: ConfirmKind) {
        if self.settings.confirm_actions {
            self.confirm = Some(k);
        } else {
            self.execute(k);
        }
    }

    pub fn go_home(&mut self) {
        self.tab = Tab::Install;
        self.category = "All".into();
        self.search.clear();
    }

    pub fn execute(&mut self, k: ConfirmKind) {
        match k {
            ConfirmKind::Install => {
                let list: Vec<_> = self.data.apps.iter().filter(|a| self.sel_apps.contains(&a.id)).cloned().collect();
                let local = self.local_dir();
                let threads = self.settings.download_threads;
                let verify = self.settings.verify_signatures;
                self.spawn(move |sh| {
                    for a in &list {
                        install::install_app(a, local.as_deref(), threads, verify, sh);
                    }
                });
            }
            ConfirmKind::Tweaks { undo } => {
                let list: Vec<_> = self.data.tweaks.iter().filter(|x| self.sel_tweaks.contains(&x.id)).cloned().collect();
                let rp = self.settings.restore_point && !undo;
                self.spawn(move |sh| {
                    if rp {
                        tweaks::create_restore_point(sh);
                    }
                    for x in &list {
                        tweaks::run(x, undo, sh);
                    }
                    sh.log(sh.t(
                        "Some tweaks need a sign-out or reboot to take effect.",
                        "Часть твиков заработает после выхода из системы или перезагрузки.",
                    ));
                });
            }
            ConfirmKind::Remove => {
                let list: Vec<_> = self.data.appx.iter().filter(|a| self.sel_appx.contains(&a.id)).cloned().collect();
                self.spawn(move |sh| list.iter().for_each(|e| install::remove_appx(e, sh)));
            }
            ConfirmKind::Restore => {
                let list: Vec<_> = self.data.appx.iter().filter(|a| self.sel_appx.contains(&a.id)).cloned().collect();
                self.spawn(move |sh| list.iter().for_each(|e| install::install_appx(e, sh)));
            }
            ConfirmKind::Office(a) => self.run_office(a),
            ConfirmKind::Maintenance(i) => {
                if let Some(m) = system::MAINT.get(i) {
                    self.spawn(move |sh| system::run_maint(m, sh));
                }
            }
        }
    }
}

impl App {
    pub fn run_office(&mut self, a: OfficeAction) {
        if a == OfficeAction::Download && self.office.folder.trim().is_empty() {
            self.office.folder = office::default_folder();
        }
        let st = self.office.clone();
        match a {
            OfficeAction::Install => self.spawn(move |sh| office::run(OfficeMode::Install, &st, sh)),
            OfficeAction::Download => self.spawn(move |sh| office::run(OfficeMode::Download, &st, sh)),
            OfficeAction::Remove => self.spawn(move |sh| office::run(OfficeMode::Remove, &st, sh)),
            OfficeAction::RepairQuick => self.spawn(move |sh| office::repair(false, &st, sh)),
            OfficeAction::RepairFull => self.spawn(move |sh| office::repair(true, &st, sh)),
            OfficeAction::Update => self.spawn(move |sh| office::update(sh)),
            OfficeAction::Status => self.spawn(move |sh| office::status(sh)),
            OfficeAction::Key => self.spawn(move |sh| office::input_key(&st.key, sh)),
        }
    }
}

