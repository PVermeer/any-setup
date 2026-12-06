use super::update_yaml::{PackageManager, UpdatePageYaml};
use crate::application::{
    pages::{DynPage, NavPage, PrefNavPageBuild},
    task_manager::{
        TaskManager, TaskStatus,
        actions::{ActionState, IsAction, rpm_ostree::RpmOstreeAction},
        user_execution_context::UserExecutionContext,
    },
};
use gtk::{
    Label, glib,
    prelude::{BoxExt, WidgetExt},
};
use libadwaita::{
    ButtonRow, NavigationPage, PreferencesGroup, Spinner,
    prelude::{PreferencesGroupExt, PreferencesPageExt},
};
use std::{rc::Rc, sync::Arc};
use tracing::debug;

pub struct UpdatePage {
    yaml: UpdatePageYaml,
    nav_page: NavigationPage,
    task_manager: Rc<TaskManager>,
    user_context: Arc<UserExecutionContext>,
    header_label: Label,
    header_spinner: Spinner,
    update_row: ButtonRow,
}

impl UpdatePage {
    const IS_CHECKING: &str = "Checking for updates";
    const NOT_CHECKED: &str = "Not checked for updates";
    const UPDATE_AVAILABE: &str = "Update available";
    const NO_UPDATES: &str = "System is up to date";
    const RUN_UPDATES: &str = "Install updates";
    const IS_RUNNING: &str = "Running updates";
    const ERROR: &str = "Failed to fetch updates";

    pub fn new(
        yaml: UpdatePageYaml,
        task_manager: &Rc<TaskManager>,
        user_context: &Arc<UserExecutionContext>,
    ) -> Rc<Self> {
        let PrefNavPageBuild {
            nav_page,
            nav_view: _,
            prefs_page,
        } = Self::build_preferences_nav_page(&yaml.title);

        let (header_suffix, header_label, header_spinner) = Self::build_header();
        let update_row = Self::build_updates_row();

        let pref_group = PreferencesGroup::builder()
            .title("System update")
            .header_suffix(&header_suffix)
            .separate_rows(true)
            .build();
        pref_group.add(&update_row);

        prefs_page.add(&pref_group);

        let this = Rc::new(Self {
            yaml,
            nav_page,
            task_manager: task_manager.clone(),
            user_context: user_context.clone(),
            header_label,
            header_spinner,
            update_row,
        });

        this.connect_updates_row();
        this.check_for_updates();

        this
    }

    fn check_for_updates(self: &Rc<Self>) {
        let self_clone = self.clone();

        glib::spawn_future_local(async move {
            debug!("Checking for system updates");

            self_clone.header_spinner.set_visible(true);
            self_clone.header_spinner.set_visible(true);
            self_clone.update_row.set_sensitive(false);
            self_clone.header_label.set_label(Self::IS_CHECKING);

            match self_clone.yaml.package_manager {
                PackageManager::RpmOstree => {
                    let rpm_ostree_state = RpmOstreeAction::Update
                        .get_status_async(&self_clone.user_context, false)
                        .await;

                    match rpm_ostree_state {
                        ActionState::Available => {
                            debug!("rpm-ostree update available");
                            self_clone.header_label.set_label(Self::UPDATE_AVAILABE);
                        }

                        ActionState::Done => {
                            debug!("No rpm-ostree update found");
                            self_clone.header_label.set_label(Self::NO_UPDATES);
                        }

                        ActionState::UnAvailable(_reason) => {
                            debug!("Something went wrong");
                            self_clone.header_label.set_label(Self::ERROR);
                        }
                    }
                }
            }

            self_clone.header_spinner.set_visible(false);
            self_clone.header_spinner.set_visible(false);
            self_clone.update_row.set_sensitive(true);
        });
    }

    fn build_header() -> (gtk::Box, Label, Spinner) {
        let content_box = gtk::Box::builder().spacing(12).build();
        let spinner = Spinner::builder().visible(false).build();
        let label = Label::builder()
            .label(Self::NOT_CHECKED)
            .opacity(0.8)
            .build();
        content_box.append(&label);
        content_box.append(&spinner);

        (content_box, label, spinner)
    }

    fn build_updates_row() -> ButtonRow {
        ButtonRow::builder()
            .start_icon_name("software-update-available-symbolic")
            .title(Self::RUN_UPDATES)
            .build()
    }

    fn connect_updates_row(self: &Rc<Self>) {
        let action_runner = self.yaml.action_runner(&self.user_context);
        let self_clone = self.clone();

        self.update_row.connect_activated(move |button_row| {
            button_row.remove_css_class("destructive-action");

            let spinner = self_clone.header_spinner.clone();
            button_row.set_sensitive(false);
            self_clone.header_label.set_label(Self::IS_RUNNING);
            spinner.set_visible(true);

            let self_clone = self_clone.clone();
            let self_clone2 = self_clone.clone();
            let button_row = button_row.clone();

            let _ = self_clone
                .task_manager
                .add(&action_runner, move |event| match event.status {
                    TaskStatus::Finished { .. } | TaskStatus::Failed { .. } => {
                        spinner.set_visible(false);
                        button_row.set_sensitive(true);

                        let mut success = false;

                        if let TaskStatus::Finished { ref results } = event.status {
                            success = results.success;
                        }

                        if success {
                            self_clone2.header_label.set_label(Self::NO_UPDATES);
                        } else {
                            self_clone2.header_label.set_label(Self::ERROR);
                            button_row.add_css_class("destructive-action");
                        }
                    }

                    TaskStatus::Added | TaskStatus::Started | TaskStatus::Progress { .. } => {}
                });
        });
    }
}

impl NavPage for UpdatePage {
    fn get_navpage(&self) -> &NavigationPage {
        &self.nav_page
    }

    fn get_section(&self) -> Option<&str> {
        self.yaml.section.as_deref()
    }

    fn get_icon(&self) -> Option<&str> {
        self.yaml.icon.as_deref()
    }
}

impl DynPage for UpdatePage {}
