pub struct RetryQueue {
    pending: Vec<FailedOutcall>,
}

pub struct FailedOutcall {
    outcall_type: OutcallType,
    payload: Vec<u8>,
    attempts: u8,
    next_retry: u64,
}

impl RetryQueue {
    pub fn add(&mut self, outcall: FailedOutcall) {
        self.pending.push(outcall);
    }
    
    pub fn process(&mut self) {
        // Called by heartbeat
        let now = ic_cdk::api::time();
        
        for outcall in &mut self.pending {
            if now >= outcall.next_retry {
                match self.retry(outcall) {
                    Ok(_) => {
                        // Remove from queue
                    },
                    Err(_) => {
                        outcall.attempts += 1;
                        outcall.next_retry = now + exponential_backoff(outcall.attempts);
                        
                        if outcall.attempts > 5 {
                            // Give up, log error
                        }
                    }
                }
            }
        }
    }
}
