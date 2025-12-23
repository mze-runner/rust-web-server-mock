use serde::{Deserialize };
use crate::http::schemas::fields::{
    EmailField, 
    PasswordField, 
    // General fields // 
    DateField,
    // tasks // 
    TasksTitleField,
    TaskDescriptionField,
};

/// Request body for POST /providers/self/signup
#[derive(Debug, Deserialize, garde::Validate)]
#[serde(deny_unknown_fields)]
pub struct SignupRequest {
    #[garde(dive)]
    pub email: EmailField,
    #[garde(dive)]
    pub password: PasswordField,
}

// Tasks Requests

#[derive(Debug, Deserialize, garde::Validate)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    #[garde(dive)]
    pub title: TasksTitleField,
    #[garde(dive)]
    #[serde(default)]
    pub description: TaskDescriptionField,
    #[garde(dive)]
    #[serde(default)]
    pub due_date: DateField,
    // pub priority: Option<u8>, // 1-5
}
