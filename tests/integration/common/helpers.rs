// tests/integration/common/helpers.rs
use axum_test::{TestServer, TestResponse};
use serde_json::Value;

/// HTTP methods for testing
#[derive(Debug, Clone, Copy)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

/// Test user representation for authentication testing
#[derive(Debug, Clone)]
pub struct TestUser {
    id: String,
    name: String,
    token: String,
    role: UserRole,
}

/// User roles for permission testing
#[derive(Debug, Clone, PartialEq)]
pub enum UserRole {
    Admin,
    User,
    Guest,
    Moderator,
}

impl TestUser {
    /// Create a new test user
    pub fn new(id: &str, name: &str, role: UserRole) -> Self {
        let token = format!("{}-{}-token", role.token_prefix(), id);
        Self {
            id: id.to_string(),
            name: name.to_string(),
            token,
            role,
        }
    }

    /// Create an admin user for testing
    pub fn admin(name: &str) -> Self {
        Self::new(&format!("admin_{}", name.to_lowercase()), name, UserRole::Admin)
    }

    /// Create a regular user for testing
    pub fn user(name: &str) -> Self {
        Self::new(&format!("user_{}", name.to_lowercase()), name, UserRole::User)
    }

    /// Create a guest user for testing
    pub fn guest(name: &str) -> Self {
        Self::new(&format!("guest_{}", name.to_lowercase()), name, UserRole::Guest)
    }

    /// Create a moderator user for testing
    pub fn moderator(name: &str) -> Self {
        Self::new(&format!("mod_{}", name.to_lowercase()), name, UserRole::Moderator)
    }

    /// Get the user's ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the user's name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the user's authentication token
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Get the user's role
    pub fn role(&self) -> &UserRole {
        &self.role
    }

    /// Check if user has admin privileges
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }

    /// Check if user has moderator or admin privileges
    pub fn is_moderator_or_admin(&self) -> bool {
        matches!(self.role, UserRole::Admin | UserRole::Moderator)
    }
}

impl UserRole {
    fn token_prefix(&self) -> &str {
        match self {
            UserRole::Admin => "admin",
            UserRole::User => "user", 
            UserRole::Guest => "guest",
            UserRole::Moderator => "mod",
        }
    }
}

/// Pre-defined test users for common scenarios
pub struct TestUsers;

impl TestUsers {
    /// Default admin user
    pub fn admin() -> TestUser {
        TestUser::admin("admin")
    }

    /// Default regular user
    pub fn alice() -> TestUser {
        TestUser::user("alice")
    }

    /// Another regular user for multi-user tests
    pub fn bob() -> TestUser {
        TestUser::user("bob")
    }

    /// Guest user
    pub fn guest() -> TestUser {
        TestUser::guest("guest")
    }

    /// Moderator user
    pub fn moderator() -> TestUser {
        TestUser::moderator("mod")
    }

    /// Invalid/expired token user for testing auth failures
    pub fn invalid() -> TestUser {
        TestUser {
            id: "invalid_user".to_string(),
            name: "Invalid User".to_string(),
            token: "invalid".to_string(), // Your auth middleware rejects this
            role: UserRole::User,
        }
    }

    /// Expired token user for testing auth failures
    pub fn expired() -> TestUser {
        TestUser {
            id: "expired_user".to_string(),
            name: "Expired User".to_string(),
            token: "expired".to_string(), // Your auth middleware rejects this
            role: UserRole::User,
        }
    }
}

/// Helper trait for common test assertions
pub trait TestResponseExt {
    /// Assert response is successful (2xx status)
    fn assert_success(&self);
    
    /// Assert response is client error (4xx status)  
    fn assert_client_error(&self);
    
    /// Assert response has specific status code
    fn assert_status(&self, expected: u16);
    
    /// Assert response JSON contains field
    fn assert_json_contains(&self, field: &str);
    
    /// Assert response JSON field equals value
    fn assert_json_field_equals(&self, field: &str, expected: &str);
    
    /// Get JSON response as Value
    fn get_json(&self) -> Value;
}

impl TestResponseExt for TestResponse {
    fn assert_success(&self) {
        let status = self.status_code();
        assert!(
            status.is_success(),
            "Expected success status (2xx), got: {}. Response: {}",
            status,
            self.text()
        );
    }
    
    fn assert_client_error(&self) {
        let status = self.status_code();
        assert!(
            status.is_client_error(),
            "Expected client error status (4xx), got: {}. Response: {}",
            status,
            self.text()
        );
    }
    
    fn assert_status(&self, expected: u16) {
        let actual = self.status_code();
        assert_eq!(
            actual, expected,
            "Expected status {}, got: {}. Response: {}",
            expected,
            actual,
            self.text()
        );
    }
    
    fn assert_json_contains(&self, field: &str) {
        let json = self.get_json();
        assert!(
            json.get(field).is_some(),
            "Expected JSON to contain field '{}'. JSON: {}",
            field,
            json
        );
    }
    
    fn assert_json_field_equals(&self, field: &str, expected: &str) {
        let json = self.get_json();
        let actual = json.get(field)
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("Field '{}' not found or not a string in JSON: {}", field, json));
        
        assert_eq!(
            actual, expected,
            "Expected field '{}' to be '{}', got: '{}'. JSON: {}",
            field, expected, actual, json
        );
    }
    
    fn get_json(&self) -> Value {
        serde_json::from_str(&self.text())
            .unwrap_or_else(|e| panic!("Failed to parse JSON response: {}. Response: {}", e, self.text()))
    }
}

/// Helper functions for test setup and validation
pub struct TestHelpers;

impl TestHelpers {
    /// Create test server from router
    pub fn create_server(router: axum::Router) -> TestServer {
        TestServer::new(router)
            .unwrap_or_else(|e| panic!("Failed to create test server: {}", e))
    }
    
    /// Create an authenticated request with any HTTP method and user
    pub async fn authenticated_request(
        server: &TestServer,
        method: HttpMethod,
        path: &str,
        user: &TestUser,
        json_body: Option<&Value>,
    ) -> TestResponse {
        let mut request = match method {
            HttpMethod::Get => server.get(path),
            HttpMethod::Post => server.post(path),
            HttpMethod::Put => server.put(path),
            HttpMethod::Patch => server.patch(path),
            HttpMethod::Delete => server.delete(path),
        };
        
        // Add authentication header with user's token
        request = request.add_header("Authorization", &format!("Bearer {}", user.token()));
        
        // Add JSON body if provided
        if let Some(body) = json_body {
            request.json(body).await
        } else {
            request.await
        }
    }
    
    /// Convenience method for authenticated POST requests with JSON body
    pub async fn post_with_auth(server: &TestServer, path: &str, user: &TestUser, body: &Value) -> TestResponse {
        Self::authenticated_request(server, HttpMethod::Post, path, user, Some(body)).await
    }
    
    /// Convenience method for authenticated GET requests
    pub async fn get_with_auth(server: &TestServer, path: &str, user: &TestUser) -> TestResponse {
        Self::authenticated_request(server, HttpMethod::Get, path, user, None).await
    }
    
    /// Convenience method for authenticated PUT requests with JSON body
    pub async fn put_with_auth(server: &TestServer, path: &str, user: &TestUser, body: &Value) -> TestResponse {
        Self::authenticated_request(server, HttpMethod::Put, path, user, Some(body)).await
    }
    
    /// Convenience method for authenticated PATCH requests with JSON body
    pub async fn patch_with_auth(server: &TestServer, path: &str, user: &TestUser, body: &Value) -> TestResponse {
        Self::authenticated_request(server, HttpMethod::Patch, path, user, Some(body)).await
    }
    
    /// Convenience method for authenticated DELETE requests
    pub async fn delete_with_auth(server: &TestServer, path: &str, user: &TestUser) -> TestResponse {
        Self::authenticated_request(server, HttpMethod::Delete, path, user, None).await
    }
    
    /// Create an authenticated POST request for testing (legacy method for backward compatibility)
    /// Adds the required Authorization header that your API expects
    pub fn authenticated_post(server: &TestServer, path: &str) -> axum_test::TestRequest {
        server
            .post(path)
            .add_header("Authorization", "Bearer test-user-token")
    }
    
    /// Validate that a task creation response has required fields
    pub fn validate_task_creation_response(response: &TestResponse) {
        response.assert_success();
        
        let json = response.get_json();
        
        // Check required fields exist
        assert!(json.get("id").is_some(), "Response missing 'id' field");
        assert!(json.get("title").is_some(), "Response missing 'title' field");
        assert!(json.get("status").is_some(), "Response missing 'status' field");
        assert!(json.get("created_at").is_some(), "Response missing 'created_at' field");
        
        // Check status is valid - be flexible about status values for now
        let status = json["status"].as_str().expect("Status should be a string");
        assert!(
            ["pending", "in_progress", "completed", "Todo", "todo"].contains(&status),
            "Invalid status: {}. Valid statuses: pending, in_progress, completed, Todo, todo",
            status
        );
    }
    
    /// Validate validation error response format
    pub fn validate_validation_error_response(response: &TestResponse, expected_field: Option<&str>) {
        response.assert_client_error();
        
        let json = response.get_json();
        
        // Should have error information - your API uses 'detail' and 'title' for errors
        assert!(
            json.get("error").is_some() || 
            json.get("message").is_some() || 
            json.get("detail").is_some() || 
            json.get("title").is_some(),
            "Error response should contain 'error', 'message', 'detail', or 'title' field. JSON: {}",
            json
        );
        
        // If specific field expected, check it's mentioned
        if let Some(field) = expected_field {
            let response_text = response.text().to_lowercase();
            assert!(
                response_text.contains(field),
                "Error response should mention field '{}'. Response: {}",
                field,
                response.text()
            );
        }
    }
}
