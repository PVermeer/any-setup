use super::YamlPage;
use crate::application::task_manager::{
    action_runner::ActionRunner,
    actions::{Action, rpm_ostree::RpmOstreeAction},
    user_execution_context::UserExecutionContext,
};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum PackageManager {
    RpmOstree,
}

#[derive(Deserialize, Debug)]
pub struct UpdatePageYaml {
    pub title: String,
    pub section: Option<String>,
    pub icon: Option<String>,
    pub package_manager: PackageManager,
}

impl UpdatePageYaml {
    pub fn action_runner(&self, user_context: &Arc<UserExecutionContext>) -> Arc<ActionRunner> {
        match self.package_manager {
            PackageManager::RpmOstree => {
                let action = Action::RpmOstree(RpmOstreeAction::Update);
                ActionRunner::new(&self.title, &[action], user_context)
            }
        }
    }
}

impl YamlPage for UpdatePageYaml {
    fn action_runners(
        &self,
        user_context: &Arc<UserExecutionContext>,
    ) -> HashMap<u64, Arc<ActionRunner>> {
        let mut map = HashMap::new();

        let action_runner = self.action_runner(user_context);
        map.insert(action_runner.get_id(), action_runner);

        map
    }
}
