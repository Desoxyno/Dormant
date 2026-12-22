use crate::{config::TIMEOUT};

pub enum PowerDecision {
    StayAwake,
    Suspend,
}

pub struct DecisionEngine {
    inactivity_counter: u64,
}

impl DecisionEngine {
    pub fn new() -> Self {
        Self {
            inactivity_counter: 0,
        }   
    } 
    pub fn reset(&mut self) {
        self.inactivity_counter = 0
    } 
    pub fn get_inactivity(&self) -> u64 {
        return self.inactivity_counter
    }
    pub fn update(&mut self, is_idle: bool) -> PowerDecision {
        if is_idle {
            self.inactivity_counter += 1;
            if self.inactivity_counter >= TIMEOUT {
                return PowerDecision::Suspend
            }
            else {
                return PowerDecision::StayAwake
            }
        }
        else {
            self.reset();
            PowerDecision::StayAwake
        }
    }
}