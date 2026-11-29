use crate::application::{
    pages::settings_yaml::Switch,
    task_manager::{
        TaskEvent, TaskManager, TaskStatus, action_runner::ActionRunner, actions::ActionState,
        user_execution_context::UserExecutionContext,
    },
};
use gtk::{glib, prelude::WidgetExt};
use libadwaita::{
    Spinner, SwitchRow,
    prelude::{ActionRowExt, PreferencesRowExt},
};
use std::{cell::Cell, rc::Rc, sync::Arc};
use tracing::warn;

pub struct SwitchRowApp {
    pub switch_row: SwitchRow,
    pub switch: Rc<Switch>,
    task_manager: Rc<TaskManager>,
    spinner: Spinner,
    user_context: Arc<UserExecutionContext>,
    action_runner: Arc<ActionRunner>,
    action_runner_undo: Arc<ActionRunner>,
    disable_active_notify: Cell<bool>,
}

impl SwitchRowApp {
    pub fn new(
        switch: &Switch,
        task_manager: &Rc<TaskManager>,
        user_context: &Arc<UserExecutionContext>,
    ) -> Rc<Self> {
        let switch = Rc::new(switch.clone());

        let switch_row = SwitchRow::builder()
            .title(&switch.title)
            .use_markup(false)
            .sensitive(false)
            .build();
        if let Some(subtitle) = &switch.subtitle {
            switch_row.set_subtitle(subtitle);
        }

        let spinner = Spinner::new();
        spinner.set_visible(true);
        switch_row.add_suffix(&spinner);

        let action_runner = ActionRunner::new(&switch.title, &switch.actions, user_context);
        let action_runner_undo = action_runner.to_undo();

        let this = Rc::new(Self {
            switch_row,
            switch: switch.clone(),
            task_manager: task_manager.clone(),
            spinner,
            user_context: user_context.clone(),
            action_runner,
            action_runner_undo,
            disable_active_notify: Cell::new(false),
        });

        this.set_active_from_status();
        this.connect_switch_row();

        this
    }

    fn set_active_no_notify(&self, is_active: bool) {
        let previous = self.disable_active_notify.replace(true);
        self.switch_row.set_active(is_active);
        self.disable_active_notify.set(previous);
    }

    fn connect_switch_row(self: &Rc<Self>) {
        let self_clone = self.clone();

        self.switch_row.connect_active_notify(move |switch_row| {
            if self_clone.disable_active_notify.get() {
                return;
            }

            switch_row.set_sensitive(false);
            self_clone.spinner.set_visible(true);

            let action_runner = self_clone.action_runner.clone();
            let action_runner_undo = self_clone.action_runner_undo.clone();
            let self_clone = self_clone.clone();

            if switch_row.is_active() {
                let _ = self_clone
                    .clone()
                    .task_manager
                    .add(&action_runner, move |event| {
                        self_clone.set_active_from_task_event(event);
                    });
            } else {
                let _ = self_clone
                    .clone()
                    .task_manager
                    .add(&action_runner_undo, move |event| {
                        self_clone.set_active_from_task_event(event);
                    });
            }
        });
    }

    fn set_active_from_status(self: &Rc<Self>) {
        let self_clone = self.clone();

        glib::spawn_future_local(async move {
            let action_state = self_clone
                .switch
                .get_status(&self_clone.user_context, false)
                .await;
            let is_actionable = matches!(action_state, ActionState::Available | ActionState::Done);

            self_clone.set_active_no_notify(matches!(action_state, ActionState::Done));
            self_clone.switch_row.set_sensitive(is_actionable);
            self_clone.spinner.set_visible(false);

            if !is_actionable {
                warn!(
                    switch_action = self_clone.switch_row.title().to_string(),
                    %action_state,
                    "Not actionable"
                );
            }

            if cfg!(debug_assertions) && !is_actionable {
                self_clone.switch_row.set_sensitive(true);
                self_clone.spinner.set_visible(false);
            }
        });
    }

    fn set_active_from_task_event(self: &Rc<Self>, event: &TaskEvent) {
        match event.status {
            TaskStatus::Finished { .. } | TaskStatus::Failed { .. } => {
                self.set_active_from_status();
            }
            _ => {}
        }
    }
}
