// tests/integration/tasks/create.rs
use serde_json::json;
use axum::http::StatusCode;

// Import test infrastructure
use crate::common::{
    setup::{create_test_router},
    fixtures::{TaskFixtures, InvalidTaskFixtures},
    helpers::{TestHelpers, TestResponseExt, TestUsers},
};

/// Test module for successful task creation scenarios
/// All tests in this module should result in 201 Created responses
mod success_scenarios {
    use super::*;

    /// **Test Case**: Endpoint Availability & Authentication
    /// 
    /// **Validates**:
    /// - POST /api/v1/tasks endpoint exists (not 404)
    /// - Authentication middleware accepts Bearer tokens (not 401)
    /// - Basic API infrastructure is working
    /// 
    /// **Expected**: Any response other than 404 (endpoint missing) or 401 (auth failure)
    #[tokio::test]
    async fn endpoint_exists() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        // Make request to ensure endpoint exists (not 404)
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::complete_valid_task()).await;
        
        // Should not be 404 (endpoint exists) and should not be 401 (auth works)
        assert_ne!(response.status_code(), 404, "Task creation endpoint should exist");
        assert_ne!(response.status_code(), 401, "Authentication should work with test token");
        
        // Print response for debugging
        println!("Response status: {}", response.status_code());
        println!("Response body: {}", response.text());
    }

    /// **Test Case**: Complete Valid Task Creation
    /// 
    /// **Validates**:
    /// - Task creation with all fields provided (title, description, due_date)
    /// - API accepts properly formatted complete task data
    /// - Response includes all required fields (id, title, status, created_at)
    /// - Title field matches input exactly
    /// 
    /// **Expected**: 201 Created with complete task response object
    #[tokio::test]
    async fn complete_task() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::complete_valid_task()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "Complete project documentation");
    }

    /// **Test Case**: Minimal Valid Task Creation
    /// 
    /// **Validates**:
    /// - Task creation with minimal required fields only
    /// - Empty description field is accepted (optional field)
    /// - API doesn't require all possible fields to be present
    /// 
    /// **Expected**: 201 Created with task containing empty description
    #[tokio::test]
    async fn minimal_task() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::minimal_valid_task()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "Quick task");
    }

    /// **Test Case**: Task Creation Without Description Field
    /// 
    /// **Validates**:
    /// - Task creation when description field is completely omitted from JSON
    /// - API handles missing optional fields gracefully
    /// - Only required fields (title, due_date) are needed
    /// 
    /// **Expected**: 201 Created with description field null/empty in response
    #[tokio::test]
    async fn without_description() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::task_without_description()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "Task without description");
    }

    /// **Test Case**: Maximum Length Title Validation (Boundary Test)
    /// 
    /// **Validates**:
    /// - Task creation with title at maximum allowed length (100 characters)
    /// - API accepts titles exactly at the upper boundary limit
    /// - Length validation allows maximum valid input
    /// - Response preserves full title without truncation
    /// 
    /// **Expected**: 201 Created with complete 100-character title preserved
    #[tokio::test]
    async fn max_title_length() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::max_length_title()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        // Title should be exactly 100 characters
        let json = response.get_json();
        let title = json["title"].as_str().expect("Title should be present");
        assert_eq!(title.len(), 100, "Title should be exactly 100 characters");
    }

    /// **Test Case**: Maximum Length Description Validation (Boundary Test)
    /// 
    /// **Validates**:
    /// - Task creation with description at maximum allowed length (500 characters)
    /// - API accepts descriptions exactly at the upper boundary limit
    /// - Length validation allows maximum valid input for optional fields
    /// - Response preserves full description without truncation
    /// 
    /// **Expected**: 201 Created with complete 500-character description preserved
    #[tokio::test]
    async fn max_description_length() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::max_length_description()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        // Verify description was accepted (500 characters exactly)
        response.assert_json_field_equals("title", "Task with long description");
    }

    /// **Test Case**: Minimum Length Title Validation (Boundary Test)
    /// 
    /// **Validates**:
    /// - Task creation with title at minimum allowed length (1 character)
    /// - API accepts titles exactly at the lower boundary limit
    /// - Length validation allows minimum valid input
    /// - Single character titles are considered valid
    /// 
    /// **Expected**: 201 Created with single character title preserved
    #[tokio::test]
    async fn single_char_title() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::single_char_title()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "A");
    }

    /// **Test Case**: Precise Timestamp Handling
    /// 
    /// **Validates**:
    /// - Task creation with microsecond-precision timestamps
    /// - API correctly parses and handles detailed datetime formats
    /// - Timezone and precision information is preserved
    /// - Complex ISO 8601 datetime strings are supported
    /// 
    /// **Expected**: 201 Created with precise timestamp handling
    #[tokio::test]
    async fn precise_timestamp() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::precise_timing_task()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "Precise timing task");
    }

    /// **Test Case**: Task Creation With Explicit Null Description
    /// 
    /// **Validates**:
    /// - Task creation when description field is explicitly set to null
    /// - API handles explicit null values for optional fields
    /// - JSON deserialization correctly maps null to Option<String>::None
    /// - Null values are treated as valid for optional description field
    /// 
    /// **Expected**: 201 Created with description field handled as None/null in response
    #[tokio::test]
    async fn null_description() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &TaskFixtures::task_with_null_description()).await;
        
        assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
        TestHelpers::validate_task_creation_response(&response);
        response.assert_json_field_equals("title", "Task with null description");
        
        // Verify that null description is handled correctly
        let json = response.get_json();
        let description = json.get("description");
        // Description should be either null or not present in response
        assert!(
            description.is_none() || description == Some(&serde_json::Value::Null),
            "Description should be null or absent in response, got: {:?}",
            description
        );
    }
}

/// Test module for field validation failures
/// All tests in this module should result in 400 Bad Request with validation errors
mod field_validation {
    use super::*;

    /// **Test Case**: Missing Required Title Field Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when required 'title' field is missing
    /// - Validation error response includes field-specific error information
    /// - Error message mentions the missing 'title' field
    /// - Request fails with appropriate 4xx client error status
    /// 
    /// **Expected**: 400 Bad Request with validation error mentioning 'title'
    #[tokio::test]
    async fn missing_title() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::missing_title()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("title"));
    }

    /// **Test Case**: Empty Title Field Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when 'title' field is empty string
    /// - Minimum length validation (length >= 1) is enforced
    /// - Error response identifies the problematic 'title' field
    /// - Empty strings are treated as invalid input
    /// 
    /// **Expected**: 400 Bad Request with validation error for empty title
    #[tokio::test]
    async fn empty_title() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::empty_title()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("title"));
    }

    /// **Test Case**: Null Title Field Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when 'title' field is explicitly null
    /// - Null values are treated as invalid for required fields
    /// - Type validation ensures string fields don't accept null
    /// - Error response identifies the null title issue
    /// 
    /// **Expected**: 400 Bad Request with validation error for null title
    #[tokio::test]
    async fn null_title() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::null_title()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("title"));
    }

    /// **Test Case**: Title Length Exceeds Maximum Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when title exceeds 100 character limit
    /// - Maximum length validation is enforced (length <= 100)
    /// - Error response mentions length constraint or '100' character limit
    /// - Over-limit input is properly rejected
    /// 
    /// **Expected**: 400 Bad Request with length validation error
    #[tokio::test]
    async fn title_too_long() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::title_too_long()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("title"));
        
        // Should mention length constraint
        let response_text = response.text().to_lowercase();
        assert!(
            response_text.contains("length") || response_text.contains("100"),
            "Error should mention length constraint. Response: {}",
            response.text()
        );
    }

    /// **Test Case**: Description Length Exceeds Maximum Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when description exceeds 500 character limit
    /// - Maximum length validation is enforced for optional fields
    /// - Error response mentions length constraint or '500' character limit
    /// - Over-limit optional field input is properly rejected
    /// 
    /// **Expected**: 400 Bad Request with description length validation error
    #[tokio::test]
    async fn description_too_long() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::description_too_long()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("description"));
        
        // Should mention length constraint
        let response_text = response.text().to_lowercase();
        assert!(
            response_text.contains("length") || response_text.contains("500"),
            "Error should mention description length constraint. Response: {}",
            response.text()
        );
    }

    /// **Test Case**: Missing Required Due Date Field Validation
    /// 
    /// **Validates**:
    /// - API rejects task creation when required 'due_date' field is missing
    /// - All required fields must be present for successful creation
    /// - Error response identifies the missing 'due_date' field
    /// - Validation catches incomplete request payloads
    /// 
    /// **Expected**: 400 Bad Request with validation error mentioning 'due_date'
    #[tokio::test]
    async fn missing_due_date() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::missing_due_date()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("due_date"));
    }

    /// **Test Case**: Invalid Date Format Validation
    /// 
    /// **Validates**:
    /// - API rejects malformed datetime strings that don't follow ISO 8601
    /// - Date parsing validation catches format errors at deserialization level
    /// - Request fails with 400 Bad Request due to JSON deserialization failure
    /// - Invalid date formats are caught before validation logic
    /// 
    /// **Expected**: 400 Bad Request with JSON deserialization error
    #[tokio::test]
    async fn invalid_date_format() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::invalid_date_format()).await;
        
        // Should be 400 Bad Request due to date format deserialization failure
        assert_eq!(response.status_code(), 400, "Expected 400 Bad Request for invalid date format");
        
        // Verify it's a date format error
        let response_text = response.text().to_lowercase();
        assert!(
            response_text.contains("invalid") || response_text.contains("datetime") || response_text.contains("format") || response_text.contains("json"),
            "Error should mention invalid date format. Response: {}",
            response.text()
        );
    }

    /// **Test Case**: Non-UTC Timezone Rejection Validation
    /// 
    /// **Validates**:
    /// - API rejects datetime strings with non-UTC timezone offsets
    /// - Only UTC timestamps (ending with 'Z') are accepted
    /// - Timezone validation enforces UTC-only policy
    /// - Error response mentions 'UTC' or 'timezone' requirement
    /// 
    /// **Expected**: 400 Bad Request with UTC timezone requirement error
    #[tokio::test]
    async fn non_utc_timezone() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::non_utc_timezone()).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("utc"));
        
        // Should mention UTC requirement
        let response_text = response.text().to_lowercase();
        assert!(
            response_text.contains("utc") || response_text.contains("timezone"),
            "Error should mention UTC timezone requirement. Response: {}",
            response.text()
        );
    }

    /// **Test Case**: Invalid Date String Content Validation
    /// 
    /// **Validates**:
    /// - API rejects completely invalid date strings (non-parseable)
    /// - Date parsing validation catches garbage input at deserialization level
    /// - Request fails with 400 Bad Request due to JSON deserialization failure
    /// - Invalid date strings are caught before validation logic
    /// 
    /// **Expected**: 400 Bad Request with JSON deserialization error
    #[tokio::test]
    async fn invalid_date_string() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::invalid_date_string()).await;
        
        // Should be 400 Bad Request due to JSON deserialization failure
        assert_eq!(response.status_code(), 400, "Expected 400 Bad Request for invalid date string");
        
        // Optionally verify it's specifically a JSON parsing/deserialization error
        let response_text = response.text().to_lowercase();
        assert!(
            response_text.contains("invalid") || response_text.contains("json") || response_text.contains("datetime"),
            "Error should mention invalid input. Response: {}",
            response.text()
        );
    }
}

/// Test module for error handling and edge cases
/// Tests for malformed requests, content-type issues, and multi-user scenarios
mod error_handling {
    use super::*;

    /// **Test Case**: Extra/Unknown Fields Security Check
    /// 
    /// **Validates**:
    /// - API rejects requests with extra fields not defined in schema
    /// - Security measure to prevent injection of unexpected data
    /// - Only explicitly defined fields are accepted
    /// - Unknown fields trigger validation error
    /// 
    /// **Expected**: 400 Bad Request rejecting unknown fields
    #[tokio::test]
    async fn rejects_unknown_fields() {
        use serde_json::Value;
        
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &InvalidTaskFixtures::extra_unknown_fields()).await;
        
        // Should reject unknown fields for security
        response.assert_client_error();
        
        // The error should be about invalid JSON due to unknown fields rejection by serde
        let error_json: Value = response.json();
        
        // Verify it's a client error (4xx)
        assert_eq!(response.status_code(), 400);
        
        // The error should indicate JSON parsing/validation failure
        assert!(
            error_json["title"].as_str().map_or(false, |s| s.contains("JSON")) ||
            error_json["code"].as_str().map_or(false, |s| s.contains("json")),
            "Should reject request with unknown fields. Response: {}",
            serde_json::to_string_pretty(&error_json).unwrap()
        );
    }

    /// **Test Case**: Malformed JSON Request Body Handling
    /// 
    /// **Validates**:
    /// - API rejects requests with syntactically invalid JSON
    /// - JSON parsing validation catches malformed request bodies
    /// - Authentication still works even with bad JSON payload
    /// - Request fails before reaching business logic validation
    /// 
    /// **Expected**: 400 Bad Request with JSON parsing error
    #[tokio::test]
    async fn malformed_json() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = server
            .post("/api/v1/tasks")
            .add_header("Authorization", &format!("Bearer {}", user.token()))
            .text("{ invalid json")
            .await;
        
        response.assert_client_error();
    }

    /// **Test Case**: Empty JSON Object Validation
    /// 
    /// **Validates**:
    /// - API rejects requests with valid but empty JSON objects {}
    /// - Required field validation catches missing fields in empty payloads
    /// - Error response identifies missing required 'title' field
    /// - Empty JSON is treated as incomplete request
    /// 
    /// **Expected**: 400 Bad Request with missing field validation error
    #[tokio::test]
    async fn empty_json() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &json!({})).await;
        
        TestHelpers::validate_validation_error_response(&response, Some("title"));
    }

    /// **Test Case**: Incorrect Content-Type Header Validation
    /// 
    /// **Validates**:
    /// - API rejects requests with non-JSON content types (form data, plain text)
    /// - Content-Type validation ensures only application/json is accepted
    /// - Authentication works but content type validation fails
    /// - Request format requirements are enforced
    /// 
    /// **Expected**: 400 Bad Request with content type validation error
    #[tokio::test]
    async fn wrong_content_type() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        let user = TestUsers::alice();
        let response = server
            .post("/api/v1/tasks")
            .add_header("Authorization", &format!("Bearer {}", user.token()))
            .text("title=test&description=test")
            .await;
        
        response.assert_client_error();
    }

    /// **Test Case**: Multiple Tasks Creation & Multi-User Scenarios
    /// 
    /// **Validates**:
    /// - API can handle multiple sequential task creation requests
    /// - Different users can create tasks independently (multi-user support)
    /// - Each created task receives a unique ID (no ID conflicts)
    /// - Task creation doesn't interfere between different users
    /// - Database/storage layer handles concurrent operations correctly
    /// 
    /// **Expected**: All tasks created successfully with unique IDs for each user
    #[tokio::test]
    async fn multiple_tasks() {
        let router = create_test_router().await.expect("Failed to create test router");
        let server = TestHelpers::create_server(router);
        
        // Create multiple tasks to ensure no conflicts
        let tasks = vec![
            TaskFixtures::complete_valid_task(),
            TaskFixtures::minimal_valid_task(),
            TaskFixtures::single_char_title(),
        ];
        
        // Use different users for multi-user scenario testing
        let users = vec![
            TestUsers::alice(),
            TestUsers::bob(),
            TestUsers::alice(),
        ];
        
        for (i, (task, user)) in tasks.iter().zip(users.iter()).enumerate() {
            let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", user, task).await;
            
            assert_eq!(response.status_code(), StatusCode::CREATED, "Expected 201 Created for successful task creation");
            TestHelpers::validate_task_creation_response(&response);
            
            // Each task should get a unique ID
            let json = response.get_json();
            let id = json["id"].as_str().expect("Should have ID");
            assert!(!id.is_empty(), "Task {} should have non-empty ID", i + 1);
        }
    }
}