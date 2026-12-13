// In Gospel Canister - Enhanced testing

#[derive(CandidType, Deserialize, Clone)]
pub struct ScriptureTest {
    pub test_id: String,
    pub scripture: String,
    pub test_queries: Vec<String>,
    pub test_results: Vec<TestQueryResult>,
    pub status: TestStatus,
    pub created_at: u64,
}

#[derive(CandidType, Deserialize, Clone)]
pub enum TestStatus {
    Pending,
    Testing,
    Passed,
    Failed,
    Published,
}

#[derive(CandidType, Deserialize, Clone)]
pub struct TestQueryResult {
    pub query: String,
    pub response: String,
    pub quality_score: f32,
    pub passed: bool,
}

thread_local! {
    static SCRIPTURE_TESTS: RefCell<Vec<ScriptureTest>> = RefCell::new(Vec::new());
}

#[update]
fn create_scripture_test(
    scripture: String,
    test_queries: Vec<String>
) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if !is_admin(caller) {
        return Err("Only admins can create tests".to_string());
    }
    
    let test_id = format!("test_{}", ic_cdk::api::time());
    
    let test = ScriptureTest {
        test_id: test_id.clone(),
        scripture,
        test_queries,
        test_results: Vec::new(),
        status: TestStatus::Pending,
        created_at: ic_cdk::api::time(),
    };
    
    SCRIPTURE_TESTS.with(|tests| {
        tests.borrow_mut().push(test);
    });
    
    Ok(test_id)
}

#[update]
async fn run_scripture_test(test_id: String) -> Result<Vec<TestQueryResult>, String> {
    let caller = ic_cdk::caller();
    if !is_admin(caller) {
        return Err("Only admins can run tests".to_string());
    }
    
    // Get test
    let test = SCRIPTURE_TESTS.with(|tests| {
        tests.borrow()
            .iter()
            .find(|t| t.test_id == test_id)
            .cloned()
    }).ok_or("Test not found")?;
    
    // Run each test query through Flask
    let mut results = Vec::new();
    for query in &test.test_queries {
        let response = call_flask_with_test_scripture(
            &test.scripture,
            query
        ).await?;
        
        // Quality check (simple heuristic - can be improved)
        let quality_score = calculate_quality_score(&response);
        let passed = quality_score > 0.7;
        
        results.push(TestQueryResult {
            query: query.clone(),
            response,
            quality_score,
            passed,
        });
    }
    
    // Update test with results
    let all_passed = results.iter().all(|r| r.passed);
    SCRIPTURE_TESTS.with(|tests| {
        for test in tests.borrow_mut().iter_mut() {
            if test.test_id == test_id {
                test.test_results = results.clone();
                test.status = if all_passed { 
                    TestStatus::Passed 
                } else { 
                    TestStatus::Failed 
                };
            }
        }
    });
    
    Ok(results)
}

#[update]
fn publish_tested_scripture(test_id: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    if !is_admin(caller) {
        return Err("Only admins can publish".to_string());
    }
    
    // Get test
    let test = SCRIPTURE_TESTS.with(|tests| {
        tests.borrow()
            .iter()
            .find(|t| t.test_id == test_id)
            .cloned()
    }).ok_or("Test not found")?;
    
    // Verify test passed
    if !matches!(test.status, TestStatus::Passed) {
        return Err("Test must pass before publishing".to_string());
    }
    
    // Save current gospel as backup
    let current_gospel = GOSPEL.with(|g| g.borrow().clone());
    GOSPEL_HISTORY.with(|history| {
        history.borrow_mut().push(current_gospel);
    });
    
    // Publish new scripture
    GOSPEL.with(|gospel| {
        let mut g = gospel.borrow_mut();
        g.core_prompt = test.scripture.clone();
        g.version += 1;
        g.cache_version += 1;
        g.last_updated = ic_cdk::api::time();
    });
    
    // Mark test as published
    SCRIPTURE_TESTS.with(|tests| {
        for test in tests.borrow_mut().iter_mut() {
            if test.test_id == test_id {
                test.status = TestStatus::Published;
            }
        }
    });
    
    Ok(format!("Scripture published! Version: {}", 
        GOSPEL.with(|g| g.borrow().version)))
}
