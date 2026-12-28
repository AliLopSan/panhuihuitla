#[derive(Debug, Clone)]
pub struct GlobalIDPool {
    current_id: u64,
}

impl GlobalIDPool {
    pub fn new(start_id: u64) -> Self {
        Self {
            current_id: start_id,
        }
    }

    pub fn get_next_id(&mut self) -> u64 {
        let assigned_id = self.current_id;
        self.current_id = self
            .current_id
            .checked_add(1)
            .expect("Global ID pool exhausted");
        assigned_id
    }
}
