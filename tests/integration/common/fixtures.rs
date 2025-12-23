// tests/integration/common/fixtures.rs
use serde_json::{json, Value};

/// Valid test cases for task creation
pub struct TaskFixtures;

impl TaskFixtures {
    /// Complete valid task with all fields
    pub fn complete_valid_task() -> Value {
        json!({
            "title": "Complete project documentation",
            "description": "Write comprehensive API documentation for the new task management system",
            "due_date": "2025-11-20T15:30:00Z"
        })
    }

    /// Minimal valid task (empty description)
    pub fn minimal_valid_task() -> Value {
        json!({
            "title": "Quick task",
            "description": "",
            "due_date": "2025-12-01T09:00:00Z"
        })
    }

    /// Task without description field (optional)
    pub fn task_without_description() -> Value {
        json!({
            "title": "Task without description",
            "due_date": "2025-11-25T18:45:00Z"
        })
    }

    /// Maximum length title (100 chars exactly)
    pub fn max_length_title() -> Value {
        json!({
            "title": "This is a very long task title that reaches exactly one hundred characters for testing rules        ",
            "description": "Testing maximum title length validation",
            "due_date": "2025-11-30T12:00:00Z"
        })
    }

    /// Maximum description (500 chars exactly)
    pub fn max_length_description() -> Value {
        json!({
            "title": "Task with long description",
            // "description": "This is a very long description that tests the 500 character limit validation rule. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum exactly",
            "description": "This is a very long description that tests the 500 character limit validation rule. Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui official",
            "due_date": "2025-11-28T14:20:00Z"
        })
    }

    /// Single character title (minimum valid)
    pub fn single_char_title() -> Value {
        json!({
            "title": "A",
            "description": "Testing minimum title length",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Future date with microseconds
    pub fn precise_timing_task() -> Value {
        json!({
            "title": "Precise timing task",
            "description": "Testing microsecond precision",
            "due_date": "2025-11-20T15:30:45.123456Z"
        })
    }

    /// Task with explicit null description (optional field)
    pub fn task_with_null_description() -> Value {
        json!({
            "title": "Task with null description",
            "description": null,
            "due_date": "2025-11-25T18:45:00Z"
        })
    }
}

/// Invalid test cases that should fail validation
pub struct InvalidTaskFixtures;

impl InvalidTaskFixtures {
    /// Missing required title
    pub fn missing_title() -> Value {
        json!({
            "description": "Task without title should fail",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Empty title (length < 1)
    pub fn empty_title() -> Value {
        json!({
            "title": "",
            "description": "Empty title should fail validation",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Title too long (104 chars)
    pub fn title_too_long() -> Value {
        json!({
            "title": "This title is deliberately too long and exceeds the one hundred character limit set by validation rules",
            "description": "Should fail due to title length",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Description too long (501 chars)
    pub fn description_too_long() -> Value {
        json!({
            "title": "Valid title",
            "description": "This description is intentionally too long and exceeds the five hundred character limit that is enforced by the validation rules. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum. Extra text.",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Missing required due date
    pub fn missing_due_date() -> Value {
        json!({
            "title": "Task without due date",
            "description": "Should fail because due_date is required"
        })
    }

    /// Invalid date format
    pub fn invalid_date_format() -> Value {
        json!({
            "title": "Valid title",
            "description": "Testing invalid date format",
            "due_date": "2025-11-20 15:30:00"
        })
    }

    /// Non-UTC timezone (should fail)
    pub fn non_utc_timezone() -> Value {
        json!({
            "title": "Valid title", 
            "description": "Testing non-UTC timezone",
            "due_date": "2025-11-20T15:30:00+02:00"
        })
    }

    /// Invalid date string
    pub fn invalid_date_string() -> Value {
        json!({
            "title": "Valid title",
            "description": "Testing invalid date",
            "due_date": "not-a-date"
        })
    }

    /// Null title
    pub fn null_title() -> Value {
        json!({
            "title": null,
            "description": "Null title should fail",
            "due_date": "2025-11-20T10:00:00Z"
        })
    }

    /// Request with extra/unknown fields (security test)
    pub fn extra_unknown_fields() -> Value {
        json!({
            "title": "Valid task",
            "description": "Test description",
            "due_date": "2025-11-20T10:00:00Z",
            "malicious_field": "should be rejected",
            "priority": 1,
            "extra_data": {"nested": "object"}
        })
    }
}
