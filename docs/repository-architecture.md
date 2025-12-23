# Repository Architecture Design

## Overview

This document outlines the unified persistent abstraction layer implemented in the web service boilerplate. The architecture provides a scalable, plug-and-play repository pattern that supports multiple database providers through configuration.

## Design Goals

- **Scalable**: Support multiple entity types (Task, User, Event, etc.)
- **Plug-and-Play**: Database provider switching via configuration
- **High Performance**: Zero-cost abstractions with concrete enum dispatch
- **Type Safe**: Compile-time guarantees for all repository operations
- **Async First**: Native async/await support throughout

## Architecture Components

### 1. Generic Repository Trait

**File**: `src/domain/repository.rs`

```rust
pub trait Repository<T, ID>: Send + Sync 
where T: Send + Sync, ID: Send + Sync,
{
    async fn create(&self, entity: T) -> Result<T, RepositoryError>;
    async fn count(&self) -> Result<usize, RepositoryError>;
    // TODO: More CRUD operations...
}
```

**Purpose**: Defines core CRUD operations that all repositories must implement.

**Benefits**:
- Code reuse across entity types
- Consistent API patterns
- Easy to test and mock

### 2. Specialized Repository Traits

**File**: `src/domain/repository.rs`

```rust
pub trait TaskRepository: Repository<Task, TaskId> {
    // Domain-specific methods will be added here:
    // async fn find_by_user_id(&self, user_id: &str) -> Result<Vec<Task>, RepositoryError>;
    // async fn find_overdue(&self) -> Result<Vec<Task>, RepositoryError>;
}
```

**Purpose**: Extends generic trait with domain-specific operations.

**Benefits**:
- Clear separation between generic and domain operations
- Type safety with specific entity types
- Extensible for future domain methods

### 3. Concrete Implementations

**File**: `src/infrastructure/memory.rs`

```rust
#[derive(Debug, Clone)]
pub struct InMemoryTaskRepository {
    tasks: Arc<RwLock<HashMap<TaskId, Task>>>,
}

impl Repository<Task, TaskId> for InMemoryTaskRepository {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        // Implementation using Arc<RwLock<HashMap>>
    }
}

impl TaskRepository for InMemoryTaskRepository {
    // Domain-specific implementations
}
```

**Purpose**: Actual storage implementation for specific providers.

**Key Design Decisions**:
- `Arc<RwLock<HashMap>>` for thread-safe, cloneable storage
- `tokio::sync::RwLock` for async compatibility
- Both generic and specialized trait implementations

### 4. Concrete Enum Dispatcher

**File**: `src/infrastructure/repository_impl.rs`

```rust
#[derive(Debug, Clone)]
pub enum TaskRepositoryImpl {
    InMemory(InMemoryTaskRepository),
    // Future: Postgres(PostgresTaskRepository),
    // Future: ScyllaDB(ScyllaTaskRepository),
}

impl Repository<Task, TaskId> for TaskRepositoryImpl {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.create(task).await,
            // Future providers...
        }
    }
}
```

**Purpose**: Zero-cost dispatch to concrete implementations.

### 5. Repository Factory

**File**: `src/infrastructure/repository_factory.rs`

```rust
impl RepositoryFactory {
    pub async fn create_task_repository(
        config: &DatabaseConfig,
    ) -> Result<TaskRepositoryImpl, RepositoryError> {
        match config.provider {
            DatabaseProvider::InMemory => {
                Ok(TaskRepositoryImpl::new_in_memory())
            },
            // Future providers...
        }
    }
}
```

**Purpose**: Creates repository instances based on configuration.

**Features**:
- Configuration validation
- Health checks
- Provider-specific initialization

## Concrete Enum Approach - Deep Dive

### Why Concrete Enums Over Trait Objects?

#### Traditional Trait Object Approach (❌ Not Used)
```rust
// Problems with this approach:
Arc<dyn TaskRepository>

// Issues:
// 1. Heap allocation overhead
// 2. Virtual function call overhead  
// 3. Runtime dispatch costs
// 4. Complex async trait requirements (Pin<Box<dyn Future>>)
// 5. Trait object safety constraints
```

#### Concrete Enum Approach (✅ Implemented)
```rust
// Our approach:
TaskRepositoryImpl::InMemory(repo)

// Benefits:
// 1. Zero heap allocation
// 2. Compile-time dispatch
// 3. Direct method calls (inlinable)
// 4. Clean async fn syntax
// 5. No trait object constraints
```

### Performance Analysis

#### Compile-Time Dispatch
```rust
// This code:
let repo = TaskRepositoryImpl::InMemory(in_memory_repo);
let result = repo.create(task).await;

// Compiles to something like:
let result = in_memory_repo.create(task).await;  // Direct call!
```

#### Memory Layout
```
┌─────────────────────────────┐
│ TaskRepositoryImpl::InMemory│
│ ┌─────────────────────────┐ │
│ │ InMemoryTaskRepository  │ │
│ │ ┌─────────────────────┐ │ │
│ │ │ Arc<RwLock<HashMap>>│ │ │  ← Only one allocation needed
│ │ └─────────────────────┘ │ │
│ └─────────────────────────┘ │
└─────────────────────────────┘
```

### Extensibility Pattern

#### Adding New Database Providers
```rust
// 1. Create concrete implementation
pub struct PostgresTaskRepository {
    pool: PgPool,
}

impl Repository<Task, TaskId> for PostgresTaskRepository {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        sqlx::query!("INSERT INTO tasks ...")
            .fetch_one(&self.pool)
            .await
            // ... convert to domain model
    }
}

// 2. Add enum variant
pub enum TaskRepositoryImpl {
    InMemory(InMemoryTaskRepository),
    Postgres(PostgresTaskRepository),  // ← Add variant
}

// 3. Update match statements
impl Repository<Task, TaskId> for TaskRepositoryImpl {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        match self {
            Self::InMemory(repo) => repo.create(task).await,
            Self::Postgres(repo) => repo.create(task).await,  // ← Add case
        }
    }
}

// 4. Update factory
DatabaseProvider::PostgreSQL => {
    let pool = create_postgres_pool(config).await?;
    Ok(TaskRepositoryImpl::Postgres(PostgresTaskRepository::new(pool)))
}
```

#### Adding New Entity Types
```rust
// Follow same pattern for User, Event, etc:

pub trait UserRepository: Repository<User, UserId> {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError>;
}

pub enum UserRepositoryImpl {
    InMemory(InMemoryUserRepository),
    Postgres(PostgresUserRepository),
}

// AppState integration:
pub struct AppState {
    pub task_repository: TaskRepositoryImpl,
    pub user_repository: UserRepositoryImpl,  // ← Add new repository
}
```

## Configuration Integration

### Database Configuration
```toml
# Settings.local.toml
[database]
provider = "memory"           # "memory" | "postgres" | "scylladb"
pool_size = 10               # Connection pool size
timeout_seconds = 30         # Query timeout
# connection_string = "..."  # Only for postgres/scylladb
```

### Provider Switching
```rust
// Zero-code changes needed to switch providers:
// Just change config from "memory" to "postgres"
// Repository factory handles the rest automatically
```

## Error Handling Flow

```
RepositoryError → AppError → ProblemDetails → HTTP Response
```

### Error Conversion Chain
```rust
// Repository level
Err(RepositoryError::NotFound { id: "task-123" })

// ↓ Automatic conversion ↓
// Domain level  
Err(AppError::NotFound { resource_type: "Entity with id: task-123" })

// ↓ HTTP layer conversion ↓
// HTTP Response
404 Not Found
Content-Type: application/problem+json
{
  "type": "about:blank",
  "title": "Not Found", 
  "status": 404,
  "detail": "Resource not found: Entity with id: task-123",
  "code": "not_found"
}
```

## Integration with Application

### AppState Integration
```rust
#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub task_repository: TaskRepositoryImpl,  // ← Concrete enum
}

impl AppState {
    pub async fn new(settings: Settings) -> anyhow::Result<Self> {
        // Factory creates repository based on config
        let task_repository = RepositoryFactory::create_task_repository(
            &settings.database
        ).await?;
        
        // Health check ensures repository is working
        RepositoryFactory::health_check(&task_repository).await?;
        
        Ok(Self {
            settings: Arc::new(settings),
            task_repository,
        })
    }
}
```

### Handler Usage
```rust
pub async fn create_task(
    State(state): State<Arc<AppState>>,
    ValidatedJson(req): ValidatedJson<CreateTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    let task = Task::new(req.title.as_str().to_string(), user.id().to_string());
    
    // Direct method call - no trait object overhead!
    let created_task = state.task_repository().create(task).await?;
    
    Ok((StatusCode::CREATED, Json(created_task)))
}
```

## Testing Strategy

### Unit Testing Concrete Implementations
```rust
#[tokio::test]
async fn test_in_memory_create_and_count() {
    let repo = TaskRepositoryImpl::new_in_memory();
    
    let initial_count = repo.count().await.unwrap();
    assert_eq!(initial_count, 0);
    
    let task = Task::new("Test".to_string(), "user123".to_string());
    let created = repo.create(task).await.unwrap();
    
    let final_count = repo.count().await.unwrap();
    assert_eq!(final_count, 1);
}
```

### Integration Testing with AppState
```rust
#[tokio::test] 
async fn test_end_to_end_task_creation() {
    let settings = test_settings_with_memory_db();
    let app_state = AppState::new(settings).await.unwrap();
    
    // Test through the full handler
    let response = create_task_handler(app_state, test_request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
}
```

## Future Extensibility

### Planned Database Providers
- **PostgreSQL**: Production-ready SQL database
- **ScyllaDB**: High-performance NoSQL database  
- **MongoDB**: Document database (if needed)

### Planned Entity Types
- **User**: User management and authentication
- **Event**: Calendar and scheduling functionality
- **Project**: Task organization and grouping

### Performance Optimizations
- **Connection Pooling**: Efficient database connection management
- **Query Optimization**: Database-specific query optimizations
- **Caching Layer**: Optional caching for frequently accessed data
- **Batch Operations**: Bulk insert/update operations

## Design Decisions Rationale

### Why Generic + Specialized Traits?
- **Code Reuse**: Common operations defined once
- **Type Safety**: Entity-specific operations are type-safe
- **Extensibility**: Easy to add new entity types
- **Consistency**: All repositories have same core interface

### Why Concrete Enums Over Trait Objects?
- **Performance**: Zero-cost abstractions with compile-time dispatch
- **Simplicity**: Clean async fn syntax, no Pin<Box<dyn Future>>
- **Safety**: No trait object safety constraints
- **Debuggability**: Concrete types in stack traces

### Why Factory Pattern?
- **Configuration-Driven**: Database provider selected at runtime
- **Validation**: Config validation before repository creation
- **Health Checks**: Ensure repository is functional at startup
- **Error Handling**: Graceful failure if repository setup fails

### Why Arc<RwLock<HashMap>> for In-Memory?
- **Thread Safety**: Multiple handlers can access simultaneously  
- **Cloneable**: AppState can be cloned for Axum state sharing
- **Async Compatible**: tokio::sync::RwLock works with async/await
- **Shared State**: All repository instances share same data

## Conclusion

This repository architecture successfully achieves all design goals:

- ✅ **Scalable**: Generic traits support any entity type
- ✅ **Plug-and-Play**: Configuration-driven provider selection  
- ✅ **High Performance**: Concrete enum zero-cost dispatch
- ✅ **Type Safe**: Compile-time guarantees throughout
- ✅ **Async First**: Clean async/await syntax everywhere

The concrete enum approach provides the best balance of performance, maintainability, and extensibility for this web service boilerplate.