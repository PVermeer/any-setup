#[macro_use]
mod action_macro;
pub mod dconf;
pub mod flatpak;
pub mod rpm_ostree;
pub mod symlink;
pub mod systemd;
pub mod user_group;

use super::user_execution_context::UserExecutionContext;
use anyhow::Result;
use dconf::DconfAction;
use flatpak::FlatpakAction;
use gtk::gio;
use rpm_ostree::RpmOstreeAction;
use serde::{Deserialize, Serialize};
use std::{fmt::Display, process::Output, sync::Arc};
use symlink::SymlinkAction;
use systemd::SystemdAction;
use user_group::UserGroupAction;

/// Extend Output with some convenience methods
pub trait OutputExt {
    fn append_stdout(&mut self, message: &str);
    fn append_stderr(&mut self, message: &str);
    fn append_output(&mut self, output: Output);
}

impl OutputExt for Output {
    fn append_stdout(&mut self, message: &str) {
        self.stdout
            .extend_from_slice(format!("{message}\n").as_bytes());
    }

    fn append_stderr(&mut self, message: &str) {
        self.stderr
            .extend_from_slice(format!("{message}\n").as_bytes());
    }

    fn append_output(&mut self, output: Output) {
        self.stdout.extend(output.stdout);
        self.stderr.extend(output.stderr);
        self.status = output.status;
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[cfg_attr(test, derive(PartialEq))]
pub enum ActionState {
    Done,
    Available,
    /// Reason
    UnAvailable(String),
}

impl Display for ActionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Done => write!(f, "done"),
            Self::Available => write!(f, "available"),
            Self::UnAvailable(reason) => write!(f, "unavailable because: {reason}"),
        }
    }
}

impl ActionState {
    pub fn to_log_message(&self) -> String {
        format!("Action is {self}.")
    }
}

pub trait IsAction: Display + Clone + Send + 'static {
    fn run_action(
        &self,
        output: &mut Output,
        user_context: &Arc<UserExecutionContext>,
        needs_user_contex: bool,
        actions: &[Action],
    ) -> Result<()>;

    fn needs_elevation(&self) -> bool;

    fn get_status(
        &self,
        user_context: &Arc<UserExecutionContext>,
        needs_user_contex: bool,
    ) -> ActionState;

    /// Async wrapper for ``get_status()``
    async fn get_status_async(
        &self,
        user_context: &Arc<UserExecutionContext>,
        needs_user_context: bool,
    ) -> ActionState {
        let self_clone = self.clone();
        let user_context = user_context.clone();

        let result =
            gio::spawn_blocking(move || self_clone.get_status(&user_context, needs_user_context))
                .await;

        result.unwrap_or(ActionState::UnAvailable("Failed to get status".to_string()))
    }

    fn fail_allowed(&self) -> bool;

    fn to_undo(&self) -> Self;

    /// This function runs before a retry is attempted
    fn before_retry(
        &self,
        output: &mut Output,
        user_context: &Arc<UserExecutionContext>,
        needs_user_contex: bool,
    ) -> Option<Result<()>>;
    fn needs_reboot(&self) -> bool;
}

#[derive(Serialize, Deserialize, Hash, Clone, Debug)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Action {
    SystemD(SystemdAction),
    RpmOstree(RpmOstreeAction),
    UserGroup(UserGroupAction),
    Flatpak(FlatpakAction),
    Dconf(DconfAction),
    Symlink(SymlinkAction),
}
// Using macro to impl because it's just a function map of IsAction to all the Actions
impl_action! {
    Action {
        SystemD,
        RpmOstree,
        UserGroup,
        Flatpak,
        Dconf,
        Symlink
    }
}
