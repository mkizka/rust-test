use std::collections::HashMap;

#[derive(Default)]
pub struct Context {
    outputs: HashMap<String, String>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_output(&mut self, task_id: &str, output: String) {
        self.outputs.insert(task_id.to_string(), output);
    }

    pub fn get_output(&self, task_id: &str) -> Option<&String> {
        self.outputs.get(task_id)
    }
}
