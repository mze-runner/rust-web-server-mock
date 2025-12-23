# Implementation Guide

## Adding New Database Providers

This guide walks through adding a new database provider to the repository architecture.

### Step 1: Create Provider Configuration

**File**: `src/config/mod.rs`

```rust
#[derive(Debug, Clone, Deserialize)]
pub enum DatabaseProvider {
    #[serde(rename = "memory")]
    InMemory,
    #[serde(rename = "postgres")]
    PostgreSQL,
    #[serde(rename = "scylladb")]  // ← Add new provider
    ScyllaDB,
}
```

### Step 2: Add Provider Dependencies

**File**: `Cargo.toml`

```toml
# ScyllaDB dependencies
scylla = { version = "0.12", optional = true }
uuid = { version = "1.0", features = ["v4"] }

[features]
scylladb = ["scylla"]
```

### Step 3: Create Concrete Implementation

**File**: `src/infrastructure/scylladb.rs`

```rust
use crate::domain::{Task, TaskId, Repository, TaskRepository, RepositoryError};
use scylla::{Session, SessionBuilder};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ScyllaTaskRepository {
    session: Arc<Session>,
    keyspace: String,
}

impl ScyllaTaskRepository {
    pub async fn new(connection_string: &str, keyspace: &str) -> Result<Self, RepositoryError> {
        let session = SessionBuilder::new()
            .known_node(connection_string)
            .build()
            .await
            .map_err(|e| RepositoryError::ConnectionFailed {
                message: format!("ScyllaDB connection failed: {}", e),
            })?;

        // Create keyspace and table if they don't exist
        let session = Arc::new(session);
        Self::setup_schema(&session, keyspace).await?;

        Ok(Self {
            session,
            keyspace: keyspace.to_string(),
        })
    }

    async fn setup_schema(session: &Session, keyspace: &str) -> Result<(), RepositoryError> {
        // Create keyspace
        let create_keyspace = format!(
            "CREATE KEYSPACE IF NOT EXISTS {} WITH replication = {{'class': 'SimpleStrategy', 'replication_factor': 1}}",
            keyspace
        );
        session.query(create_keyspace, &[]).await
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "create_keyspace".to_string(),
                message: e.to_string(),
            })?;

        // Use keyspace
        session.use_keyspace(keyspace, false).await
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "use_keyspace".to_string(),
                message: e.to_string(),
            })?;

        // Create table
        let create_table = "
            CREATE TABLE IF NOT EXISTS tasks (
                id text PRIMARY KEY,
                title text,
                user_id text,
                completed boolean,
                created_at timestamp,
                updated_at timestamp
            )
        ";
        session.query(create_table, &[]).await
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "create_table".to_string(),
                message: e.to_string(),
            })?;

        Ok(())
    }
}

impl Repository<Task, TaskId> for ScyllaTaskRepository {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        let query = format!(
            "INSERT INTO {}.tasks (id, title, user_id, completed, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
            self.keyspace
        );

        self.session
            .query(
                query,
                (
                    task.id().to_string(),
                    task.title(),
                    task.user_id(),
                    task.completed(),
                    task.created_at().timestamp_millis(),
                    task.updated_at().timestamp_millis(),
                ),
            )
            .await
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "insert_task".to_string(),
                message: e.to_string(),
            })?;

        Ok(task)
    }

    async fn count(&self) -> Result<usize, RepositoryError> {
        let query = format!("SELECT COUNT(*) FROM {}.tasks", self.keyspace);
        
        let rows = self.session
            .query(query, &[])
            .await
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "count_tasks".to_string(),
                message: e.to_string(),
            })?;

        let count = rows
            .first_row()
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "parse_count".to_string(),
                message: e.to_string(),
            })?
            .get::<i64>(0)
            .map_err(|e| RepositoryError::OperationFailed {
                operation: "extract_count".to_string(),
                message: e.to_string(),
            })? as usize;

        Ok(count)
    }
}

impl TaskRepository for ScyllaTaskRepository {
    // Domain-specific implementations will go here
}
```

### Step 4: Update Repository Implementation Enum

**File**: `src/infrastructure/repository_impl.rs`

```rust
use crate::infrastructure::memory::InMemoryTaskRepository;
#[cfg(feature = "scylladb")]
use crate::infrastructure::scylladb::ScyllaTaskRepository;

#[derive(Debug, Clone)]
pub enum TaskRepositoryImpl {
    InMemory(InMemoryTaskRepository),
    #[cfg(feature = "scylladb")]
    ScyllaDB(ScyllaTaskRepository),  // ← Add new variant
}

impl TaskRepositoryImpl {
    pub fn new_in_memory() -> Self {
        Self::InMemory(InMemoryTaskRepository::new())
    }

    #[cfg(feature = "scylladb")]
    pub fn new_scylladb(repo: ScyllaTaskRepository) -> Self {
        Self::ScyllaDB(repo)
    }
}

impl Repository<Task, TaskId> for TaskRepositoryImpl {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.create(task).await,
            #[cfg(feature = "scylladb")]
            Self::ScyllaDB(repo) => repo.create(task).await,  // ← Add dispatch
        }
    }

    async fn count(&self) -> Result<usize, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.count().await,
            #[cfg(feature = "scylladb")]
            Self::ScyllaDB(repo) => repo.count().await,  // ← Add dispatch
        }
    }
}

impl TaskRepository for TaskRepositoryImpl {
    // Domain-specific method dispatch follows same pattern
}
```

### Step 5: Update Repository Factory

**File**: `src/infrastructure/repository_factory.rs`

```rust
#[cfg(feature = "scylladb")]
use crate::infrastructure::scylladb::ScyllaTaskRepository;

impl RepositoryFactory {
    pub async fn create_task_repository(
        config: &DatabaseConfig,
    ) -> Result<TaskRepositoryImpl, RepositoryError> {
        match config.provider {
            DatabaseProvider::InMemory => {
                Ok(TaskRepositoryImpl::new_in_memory())
            }
            #[cfg(feature = "scylladb")]
            DatabaseProvider::ScyllaDB => {
                let connection_string = config.connection_string
                    .as_ref()
                    .ok_or_else(|| RepositoryError::ConfigurationError {
                        message: "ScyllaDB connection string is required".to_string(),
                    })?;

                let keyspace = config.database_name
                    .as_ref()
                    .unwrap_or(&"web_service".to_string());

                let repo = ScyllaTaskRepository::new(connection_string, keyspace).await?;
                Ok(TaskRepositoryImpl::new_scylladb(repo))
            }
            #[cfg(not(feature = "scylladb"))]
            DatabaseProvider::ScyllaDB => {
                Err(RepositoryError::UnsupportedProvider {
                    provider: "ScyllaDB".to_string(),
                    message: "ScyllaDB support not compiled in. Enable 'scylladb' feature.".to_string(),
                })
            }
        }
    }
}
```

### Step 6: Update Module Declarations

**File**: `src/infrastructure/mod.rs`

```rust
pub mod memory;
pub mod repository_impl;
pub mod repository_factory;

#[cfg(feature = "scylladb")]
pub mod scylladb;  // ← Add module declaration
```

### Step 7: Update Configuration

**File**: `Settings.local.toml`

```toml
# For ScyllaDB usage:
[database]
provider = "scylladb"
connection_string = "127.0.0.1:9042"
database_name = "web_service"
pool_size = 10
timeout_seconds = 30
```

### Step 8: Build and Test

```bash
# Build with ScyllaDB support
cargo build --features scylladb

# Run tests
cargo test --features scylladb

# Start ScyllaDB locally (if needed)
docker run --name scylla -p 9042:9042 -d scylladb/scylla
```

## Adding New Entity Types

### Step 1: Define Domain Model

**File**: `src/domain/entities/user.rs`

```rust
use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(String);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
    
    pub fn from_string(id: String) -> Self {
        Self(id)
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    id: UserId,
    email: String,
    name: String,
    created_at: SystemTime,
    updated_at: SystemTime,
}

impl User {
    pub fn new(email: String, name: String) -> Self {
        let now = SystemTime::now();
        Self {
            id: UserId::new(),
            email,
            name,
            created_at: now,
            updated_at: now,
        }
    }

    // Getters...
    pub fn id(&self) -> &UserId { &self.id }
    pub fn email(&self) -> &str { &self.email }
    pub fn name(&self) -> &str { &self.name }
    pub fn created_at(&self) -> SystemTime { self.created_at }
    pub fn updated_at(&self) -> SystemTime { self.updated_at }
}
```

### Step 2: Define Repository Traits

**File**: `src/domain/repository.rs`

```rust
use crate::domain::{User, UserId};

pub trait UserRepository: Repository<User, UserId> {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError>;
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, RepositoryError>;
}
```

### Step 3: Create Implementation Enum

**File**: `src/infrastructure/user_repository_impl.rs`

```rust
use crate::domain::{User, UserId, Repository, UserRepository, RepositoryError};
use crate::infrastructure::memory::InMemoryUserRepository;

#[derive(Debug, Clone)]
pub enum UserRepositoryImpl {
    InMemory(InMemoryUserRepository),
    // Future: Postgres(PostgresUserRepository),
}

impl UserRepositoryImpl {
    pub fn new_in_memory() -> Self {
        Self::InMemory(InMemoryUserRepository::new())
    }
}

impl Repository<User, UserId> for UserRepositoryImpl {
    async fn create(&self, user: User) -> Result<User, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.create(user).await,
        }
    }

    async fn count(&self) -> Result<usize, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.count().await,
        }
    }
}

impl UserRepository for UserRepositoryImpl {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.find_by_email(email).await,
        }
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.find_by_id(id).await,
        }
    }
}
```

### Step 4: Update AppState

**File**: `src/app/state.rs`

```rust
#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub task_repository: TaskRepositoryImpl,
    pub user_repository: UserRepositoryImpl,  // ← Add new repository
}

impl AppState {
    pub async fn new(settings: Settings) -> anyhow::Result<Self> {
        let task_repository = RepositoryFactory::create_task_repository(&settings.database).await?;
        let user_repository = RepositoryFactory::create_user_repository(&settings.database).await?;

        // Health checks
        RepositoryFactory::health_check(&task_repository).await?;
        RepositoryFactory::health_check(&user_repository).await?;

        Ok(Self {
            settings: Arc::new(settings),
            task_repository,
            user_repository,
        })
    }

    pub fn user_repository(&self) -> &UserRepositoryImpl {
        &self.user_repository
    }
}
```

## Testing New Implementations

### Unit Tests

**File**: `tests/repository/scylladb_tests.rs`

```rust
#[cfg(feature = "scylladb")]
mod scylladb_integration_tests {
    use super::*;
    use crate::infrastructure::scylladb::ScyllaTaskRepository;
    use testcontainers::{clients::Cli, images::generic::GenericImage, Container};

    async fn setup_scylla_container() -> Container<'_, GenericImage> {
        let docker = Cli::default();
        docker.run(
            GenericImage::new("scylladb/scylla", "latest")
                .with_exposed_port(9042)
                .with_wait_for(testcontainers::core::WaitFor::message_on_stdout("Scylla version"))
        )
    }

    #[tokio::test]
    async fn test_scylla_create_and_count() {
        let container = setup_scylla_container().await;
        let port = container.get_host_port_ipv4(9042);
        let connection_string = format!("127.0.0.1:{}", port);

        // Wait for ScyllaDB to be ready
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;

        let repo = ScyllaTaskRepository::new(&connection_string, "test_keyspace")
            .await
            .expect("Failed to create ScyllaDB repository");

        let initial_count = repo.count().await.unwrap();
        assert_eq!(initial_count, 0);

        let task = Task::new("Test Task".to_string(), "user123".to_string());
        let created_task = repo.create(task.clone()).await.unwrap();

        assert_eq!(created_task.title(), task.title());
        assert_eq!(created_task.user_id(), task.user_id());

        let final_count = repo.count().await.unwrap();
        assert_eq!(final_count, 1);
    }
}
```

### Integration Tests

**File**: `tests/integration/end_to_end.rs`

```rust
#[tokio::test]
async fn test_scylla_integration() {
    let mut settings = test_settings();
    settings.database.provider = DatabaseProvider::ScyllaDB;
    settings.database.connection_string = Some("127.0.0.1:9042".to_string());
    settings.database.database_name = Some("integration_test".to_string());

    let app_state = AppState::new(settings).await.expect("Failed to create app state");
    
    // Test full request cycle
    let app = create_test_app(app_state);
    let response = TestRequest::post("/tasks")
        .set_json(&json!({
            "title": "Integration Test Task"
        }))
        .send_request(&app)
        .await;

    assert_eq!(response.status(), StatusCode::CREATED);
}
```

## Performance Considerations

### Connection Pooling

```rust
// For database providers that support connection pooling
pub struct PostgresTaskRepository {
    pool: sqlx::PgPool,  // Built-in connection pooling
}

pub struct ScyllaTaskRepository {
    session: Arc<Session>,  // ScyllaDB session handles connections internally
}
```

### Batch Operations

```rust
impl Repository<Task, TaskId> for ScyllaTaskRepository {
    async fn create_batch(&self, tasks: Vec<Task>) -> Result<Vec<Task>, RepositoryError> {
        let mut batch = Batch::default();
        
        for task in &tasks {
            batch.append_statement(
                "INSERT INTO tasks (id, title, user_id, completed, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)"
            );
        }
        
        self.session.batch(&batch, tasks.iter().map(|t| (
            t.id().to_string(),
            t.title(),
            t.user_id(),
            t.completed(),
            t.created_at().timestamp_millis(),
            t.updated_at().timestamp_millis(),
        )).collect::<Vec<_>>()).await?;
        
        Ok(tasks)
    }
}
```

### Query Optimization

```rust
impl TaskRepository for ScyllaTaskRepository {
    async fn find_by_user_id(&self, user_id: &str) -> Result<Vec<Task>, RepositoryError> {
        // Use prepared statements for better performance
        let prepared = self.session
            .prepare("SELECT * FROM tasks WHERE user_id = ?")
            .await?;
            
        let rows = self.session
            .execute(&prepared, (user_id,))
            .await?;
            
        // Convert rows to Task objects...
    }
}
```

## Best Practices

### Error Handling
- Always wrap database errors in `RepositoryError`
- Provide meaningful error messages
- Include operation context in errors

### Configuration
- Use feature flags for optional database providers
- Validate configuration at startup
- Provide sensible defaults

### Testing
- Use test containers for integration tests
- Mock repositories for unit tests
- Test error conditions as well as success paths

### Performance
- Use connection pooling where available
- Implement batch operations for bulk data
- Consider read replicas for read-heavy workloads

### Security
- Never log sensitive data
- Use parameterized queries to prevent injection
- Validate all inputs at the repository boundary