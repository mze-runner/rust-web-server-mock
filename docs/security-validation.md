# Security & Validation Architecture

## Table of Contents
- [Overview](#overview)
- [Request Validation Layers](#request-validation-layers)
- [Critical Security Patterns](#critical-security-patterns)
- [Field Validation Implementation](#field-validation-implementation)
- [Error Handling Strategy](#error-handling-strategy)
- [Testing Security Requirements](#testing-security-requirements)

## Overview

This document describes the security and validation architecture implemented in the web service, focusing on defense-in-depth through multiple validation layers and strict security controls.

## Request Validation Layers

The application implements **three layers** of validation to ensure data integrity and security:

### Layer 1: JSON Deserialization (Serde)
**Purpose**: Structural validation - ensure JSON syntax and basic type matching

```rust
#[derive(Debug, Deserialize, garde::Validate)]
#[serde(deny_unknown_fields)]  // ← CRITICAL: Reject extra fields
pub struct CreateTaskRequest {
    pub title: TasksTitleField,
    #[serde(default)]
    pub description: TaskDescriptionField,
    #[serde(default)]
    pub due_date: DateField,
}
```

**What it validates:**
- ✅ Valid JSON syntax
- ✅ Field types match (string vs number vs object)
- ✅ **No extra/unknown fields present** (security requirement)

**Errors at this layer:**
- Malformed JSON: `{"title": "test"` (missing closing brace)
- Wrong type: `{"title": 123}` (number instead of string)
- **Unknown fields**: `{"title": "test", "malicious_field": "value"}`

### Layer 2: Field Deserialization (Custom Logic)
**Purpose**: Data normalization and basic field-level validation

```rust
#[derive(Debug, Deserialize, garde::Validate)]
pub struct DateField(
    #[garde(required, custom(validate_utc_datetime))]
    pub Option<chrono::DateTime<chrono::FixedOffset>>
);

impl Default for DateField {
    fn default() -> Self {
        DateField(None)  // Allow serde to succeed for missing fields
    }
}
```

**What it validates:**
- ✅ Date/time format parsing (ISO 8601)
- ✅ Email normalization (lowercase domain)
- ✅ Data type conversions

**Errors at this layer:**
- Invalid date format: `"due_date": "2025-13-45"` (invalid month/day)
- Unparseable datetime: `"due_date": "not-a-date"`

### Layer 3: Business Logic Validation (Garde)
**Purpose**: Enforce business rules and constraints

```rust
#[derive(Debug, Deserialize, garde::Validate)]
#[garde(transparent)]
pub struct TasksTitleField(
    #[garde(required, length(min = 1, max = 100))]
    pub Option<String>
);
```

**What it validates:**
- ✅ Required fields present (`#[garde(required)]`)
- ✅ Length constraints (min/max)
- ✅ Format validation (email, patterns)
- ✅ Custom business rules (UTC timezone enforcement)

**Errors at this layer:**
- Missing required field: `{"description": "test"}` (no title)
- Length violation: `{"title": ""}` (empty string)
- Business rule: `{"due_date": "2025-11-20T15:30:00+02:00"}` (non-UTC timezone)

## Critical Security Patterns

### 1. Deny Unknown Fields (Security Requirement)

**⚠️ CRITICAL SECURITY CONTROL**

```rust
#[derive(Debug, Deserialize, garde::Validate)]
#[serde(deny_unknown_fields)]  // ← Must be present on ALL request schemas
pub struct CreateTaskRequest {
    // ... fields
}
```

**Why this is critical:**
- **Mass Assignment Protection**: Prevents attackers from injecting unexpected fields
- **API Contract Enforcement**: Only explicitly defined fields are accepted
- **Data Integrity**: Prevents pollution of request data with arbitrary values
- **Future-Proofing**: New fields must be explicitly added to schema

**Attack Scenario Without This Protection:**
```json
{
  "title": "Valid task",
  "description": "Normal request",
  "due_date": "2025-11-20T10:00:00Z",
  "is_admin": true,           // ← Attacker tries to escalate privileges
  "priority": 999,            // ← Attacker manipulates internal fields
  "internal_flag": "bypass"   // ← Attacker injects unexpected data
}
```

Without `deny_unknown_fields`, these extra fields would be **silently ignored** but could:
1. Be logged and expose vulnerabilities
2. Cause issues if later added to schema without proper validation
3. Create confusion in debugging
4. Violate API contract expectations

**With Protection Enabled:**
```
400 Bad Request
{
  "title": "Invalid JSON",
  "detail": "unknown field `is_admin`, expected one of `title`, `description`, `due_date`"
}
```

### 2. Required Fields Pattern

**Problem:** Serde deserialization fails before garde validation can check requirements

```rust
// ❌ WRONG: Missing field causes JSON error, not validation error
pub struct CreateTaskRequest {
    pub due_date: DateField,  // No #[serde(default)]
}
// Missing due_date → "Invalid JSON" error
```

**Solution:** Let serde succeed, let garde validate

```rust
// ✅ CORRECT: Missing field becomes None, garde validates requirement
pub struct CreateTaskRequest {
    #[garde(dive)]
    #[serde(default)]  // ← Allow missing, default to None
    pub due_date: DateField,
}

impl Default for DateField {
    fn default() -> Self {
        DateField(None)  // ← Missing field becomes None
    }
}

pub struct DateField(
    #[garde(required, ...)]  // ← Garde checks if None
    pub Option<T>
);
```

**Result:**
```json
// Request without due_date
{"title": "Task"}

// Response (validation error, not JSON error)
{
  "errors": [
    {"field": "due_date", "message": "this field is required"}
  ]
}
```

### 3. UTC Timezone Enforcement

**Security Consideration:** Consistent timezone handling prevents temporal confusion attacks

```rust
fn validate_utc_datetime(
    datetime: &Option<chrono::DateTime<chrono::FixedOffset>>, 
    _context: &()
) -> garde::Result {
    match datetime {
        Some(dt) => {
            // Reject non-UTC timezones
            if dt.offset().local_minus_utc() != 0 {
                return Err(garde::Error::new(format!(
                    "Date must be in UTC timezone. Got timezone offset: {:+05}h", 
                    dt.offset().local_minus_utc() / 3600
                )));
            }
            Ok(())
        },
        None => Ok(()),
    }
}
```

**Why UTC-only:**
- Prevents timezone confusion in business logic
- Consistent timestamp storage and comparison
- Avoids DST-related bugs and security issues
- Simplifies auditing and compliance

## Field Validation Implementation

### Custom Field Types Pattern

Each field type encapsulates its validation rules:

```rust
// Title field: required, 1-100 chars
#[derive(Debug, Deserialize, garde::Validate)]
#[garde(transparent)]
pub struct TasksTitleField(
    #[garde(required, length(min = 1, max = 100))]
    pub Option<String>
);

impl TasksTitleField {
    pub fn as_str(&self) -> &str {
        self.0.as_deref()
            .expect("Title field should be validated before access")
    }
}

// Description field: optional, max 500 chars
#[derive(Debug, Deserialize, garde::Validate)]
#[garde(transparent)]
pub struct TaskDescriptionField(
    #[garde(length(max = 500))]
    pub Option<String>
);

impl Default for TaskDescriptionField {
    fn default() -> Self {
        TaskDescriptionField(None)
    }
}

impl TaskDescriptionField {
    pub fn as_str(&self) -> Option<&str> {
        self.0.as_deref()
    }
}
```

**Benefits:**
- Type safety: Field constraints enforced at compile time
- Reusability: Field types can be used across multiple schemas
- Consistency: Same validation rules everywhere the field is used
- Testability: Each field type can be tested independently

## Error Handling Strategy

### Validation Error Flow

```
┌─────────────────────────────────────────────────────────────┐
│ 1. HTTP Request arrives                                      │
└─────────────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│ 2. Serde Deserialization                                     │
│    - Check JSON syntax                                       │
│    - Verify field types                                      │
│    - Reject unknown fields (deny_unknown_fields)            │
│                                                              │
│    ❌ Fails → 400 "Invalid JSON"                            │
│    ✅ Success → Continue                                     │
└─────────────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│ 3. Field Deserialization (Custom Deserializers)             │
│    - Parse datetime formats                                  │
│    - Normalize email addresses                               │
│    - Apply defaults (#[serde(default)])                     │
│                                                              │
│    ❌ Fails → 400 "Invalid JSON" (format errors)            │
│    ✅ Success → Continue                                     │
└─────────────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│ 4. Garde Validation (ValidatedJson extractor)               │
│    - Check required fields                                   │
│    - Validate length constraints                             │
│    - Custom business rules (UTC, etc.)                       │
│                                                              │
│    ❌ Fails → 400 with detailed field errors               │
│    ✅ Success → Handler executes                            │
└─────────────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│ 5. Handler Business Logic                                    │
│    - All data is validated and type-safe                     │
│    - No validation checks needed in handler                  │
└─────────────────────────────────────────────────────────────┘
```

### Error Response Formats

**JSON Deserialization Error:**
```json
{
  "type": "about:blank",
  "title": "Invalid JSON",
  "status": 400,
  "detail": "unknown field `malicious_field`, expected one of `title`, `description`, `due_date`",
  "code": "invalid_json",
  "trace_id": "abc123"
}
```

**Garde Validation Error:**
```json
{
  "type": "about:blank",
  "title": "Validation Failed",
  "status": 400,
  "detail": "Request validation failed",
  "code": "validation_error",
  "errors": [
    {
      "field": "title",
      "message": "this field is required"
    },
    {
      "field": "description",
      "message": "length is greater than 500"
    }
  ],
  "trace_id": "abc123"
}
```

## Testing Security Requirements

### Extra Fields Rejection Test

```rust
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
async fn test_extra_unknown_fields_rejected() {
    let router = create_test_router().await.expect("Failed to create test router");
    let server = TestHelpers::create_server(router);
    
    let user = TestUsers::alice();
    let payload = json!({
        "title": "Valid task",
        "description": "Test description",
        "due_date": "2025-11-20T10:00:00Z",
        "malicious_field": "should be rejected",    // ← Extra field
        "priority": 1,                              // ← Extra field
        "extra_data": {"nested": "object"}          // ← Extra field
    });
    
    let response = TestHelpers::post_with_auth(&server, "/api/v1/tasks", &user, &payload).await;
    
    // Must reject with 400 Bad Request
    response.assert_client_error();
}
```

### Required Fields Test

```rust
#[tokio::test]
async fn test_missing_due_date_fails() {
    let router = create_test_router().await.expect("Failed to create test router");
    let server = TestHelpers::create_server(router);
    
    let user = TestUsers::alice();
    let response = TestHelpers::post_with_auth(
        &server, 
        "/api/v1/tasks", 
        &user, 
        &InvalidTaskFixtures::missing_due_date()  // No due_date field
    ).await;
    
    // Should be garde validation error, not JSON error
    TestHelpers::validate_validation_error_response(&response, Some("due_date"));
}
```

### UTC Timezone Enforcement Test

```rust
#[tokio::test]
async fn test_non_utc_timezone_fails() {
    let router = create_test_router().await.expect("Failed to create test router");
    let server = TestHelpers::create_server(router);
    
    let user = TestUsers::alice();
    let response = TestHelpers::post_with_auth(
        &server,
        "/api/v1/tasks",
        &user,
        &InvalidTaskFixtures::non_utc_timezone()  // "2025-11-20T15:30:00+02:00"
    ).await;
    
    TestHelpers::validate_validation_error_response(&response, Some("utc"));
    
    // Verify error message mentions UTC requirement
    let response_text = response.text().to_lowercase();
    assert!(
        response_text.contains("utc") || response_text.contains("timezone"),
        "Error should mention UTC timezone requirement"
    );
}
```

## Security Checklist

When adding new request schemas, ensure:

- [ ] `#[serde(deny_unknown_fields)]` is present on the struct
- [ ] All required fields use `Option<T>` with `#[garde(required)]`
- [ ] Required fields have `#[serde(default)]` on the struct field
- [ ] Custom field types implement `Default` trait
- [ ] Length constraints are defined (prevent DoS via large inputs)
- [ ] Datetime fields enforce UTC timezone
- [ ] Test coverage includes:
  - [ ] Extra/unknown fields rejection
  - [ ] Missing required fields
  - [ ] Length boundary tests (min, max, over-limit)
  - [ ] Format validation (dates, emails, etc.)
  - [ ] Custom business rules

## Best Practices

1. **Separation of Concerns**
   - Serde: Structural validation
   - Custom deserializers: Data normalization
   - Garde: Business logic validation

2. **Fail Fast**
   - Reject invalid requests at the earliest possible layer
   - Provide clear, actionable error messages
   - Never leak internal implementation details

3. **Defense in Depth**
   - Multiple layers of validation
   - Each layer has a specific responsibility
   - Overlapping controls provide redundancy

4. **Consistent Error Messages**
   - Same error format for all validation failures
   - Include field name and specific issue
   - Provide trace ID for debugging

5. **Test Security Controls**
   - Every security control must have a test
   - Test both positive (should work) and negative (should fail) cases
   - Document security rationale in test comments

## Related Documentation

- [Axum Extractors and Handlers](./axum.md) - Understanding the request processing pipeline
- [Error Handling Architecture](./error-handling.md) - Comprehensive error handling patterns
- [Testing Guide](./testing.md) - Integration test patterns and fixtures
