# 리팩토링 가이드 (Refactoring Guide)

## 개요

이 문서는 단일 파일(`main.rs`)로 작성된 Notion CLI를 모듈형 구조로 리팩토링한 과정을 설명합니다.

## 리팩토링 전/후 비교

### 리팩토링 전 (Single File)

```
src/
└── main.rs (251 라인)
```

**문제점:**
- 모든 코드가 한 파일에 있음
- 가독성 저하
- 테스트 어려움
- 재사용성 낮음
- 유지보수 어려움

### 리팩토링 후 (Modular Structure)

```
src/
├── main.rs (50 라인)      # 애플리케이션 진입점
├── lib.rs (10 라인)       # 라이브러리 공개 인터페이스
├── cli.rs (25 라인)       # CLI 정의
├── client.rs (140 라인)    # HTTP 클라이언트
└── models.rs (25 라인)    # 데이터 모델
```

**장점:**
- 명확한 책임 분리
- 높은 가독성
- 쉬운 테스트
- 라이브러리 재사용 가능
- 쉬운 유지보수

## 리팩토링 단계

### 1. 코드 분석

먼저 기존 코드를 분석하여 각 부분의 책임을 파악합니다:

- **데이터 구조** (line 28-49): `NotionPage`, `NotionResponse`, `SearchResponse`
- **CLI 정의** (line 6-26): `Cli`, `Commands`
- **HTTP 클라이언트** (line 51-193): `NotionClient` 및 구현
- **진입점** (line 203-250): `main` 함수

### 2. models.rs 생성

데이터 모델을 별도 모듈로 분리:

```rust
// src/models.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NotionPage {
    pub id: String,
    #[serde(rename = "created_time")]
    pub created_time: String,
    #[serde(rename = "last_edited_time")]
    pub last_edited_time: String,
    #[serde(default)]
    pub title: String,
}
// ... 기타 모델
```

**주요 포인트:**
- 모든 필드에 `pub` 키워드 추가 (외부 접근 허용)
- 관련 데이터만 포함
- 직렬화 관련 코드만 존재

### 3. cli.rs 생성

CLI 정의를 별도 모듈로 분리:

```rust
// src/cli.rs
pub use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "notion-cli")]
#[command(about = "A basic Notion CLI tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    List {
        #[arg(short, long)]
        limit: Option<u32>,
    },
    Get {
        page_id: String,
    },
    Search {
        query: String,
    },
}
```

**주요 포인트:**
- `pub use clap::{Parser, Subcommand}`로 트레이트 노출
- 모든 구조체와 enum에 `pub` 키워드
- CLI 관련 로직만 존재

### 4. client.rs 생성

HTTP 클라이언트를 별도 모듈로 분리:

```rust
// src/client.rs
use crate::models::{NotionPage, NotionResponse, SearchResponse};
use reqwest::header;
use std::env;

pub struct NotionClient {
    client: reqwest::Client,
}

impl NotionClient {
    pub fn new(api_key: String) -> Self { ... }
    pub async fn list_pages(&self, limit: Option<u32>) -> anyhow::Result<Vec<NotionPage>> { ... }
    pub async fn get_page(&self, page_id: &str) -> anyhow::Result<serde_json::Value> { ... }
    pub async fn search(&self, query: &str) -> anyhow::Result<Vec<NotionPage>> { ... }
}

pub fn get_api_key() -> anyhow::Result<String> { ... }
```

**주요 포인트:**
- `use crate::models::*`로 다른 모듈 참조
- 모든 메서드에 `pub` 키워드
- HTTP 통신 관련 로직만 존재

### 5. lib.rs 생성

라이브러리의 공개 인터페이스 정의:

```rust
// src/lib.rs
pub mod cli;
pub mod client;
pub mod models;

pub use cli::{Cli, Commands};
pub use client::NotionClient;
pub use models::{NotionPage, NotionResponse, SearchResponse};
```

**주요 포인트:**
- `pub mod`로 모듈 공개
- `pub use`로 재내보기 (re-export)
- 명확한 공개 API 정의

### 6. main.rs 리팩토링

진입점을 최소화:

```rust
// src/main.rs
use notion_cli::{cli::{Cli, Commands, Parser}, client::NotionClient, client::get_api_key};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let api_key = get_api_key()?;
    let client = NotionClient::new(api_key);

    match cli.command {
        Commands::List { limit } => { /* ... */ }
        Commands::Get { page_id } => { /* ... */ }
        Commands::Search { query } => { /* ... */ }
    }

    Ok(())
}
```

**주요 포인트:**
- 라이브러리 기능 사용 (`use notion_cli::...`)
- 애플리케이션 로직만 포함
- 명확한 진입점

### 7. Cargo.toml 업데이트

라이브러리와 바이너리 설정:

```toml
[package]
name = "notion-cli"
version = "0.1.0"
edition = "2021"

[lib]
name = "notion_cli"
path = "src/lib.rs"

[[bin]]
name = "notion-cli"
path = "src/main.rs"

[dependencies]
# ... 의존성
```

**주요 포인트:**
- `[lib]` 섹션으로 라이브러리 정의
- `[[bin]]` 섹션으로 바이너리 정의
- 라이브러리 이름은 `_` 사용 (`notion_cli`)

## Rust 모듈 시스템

### 모듈 (Modules)

```rust
mod my_module {
    // 프라이빗 (default)
    fn private_function() {}
    
    // 퍼블릭
    pub fn public_function() {}
    
    // 중첩 모듈
    pub mod nested {
        pub fn nested_function() {}
    }
}
```

### pub 키워드

```rust
// struct 필드
pub struct MyStruct {
    pub public_field: i32,
    private_field: i32,
}

// enum variant (모든 variant가 자동으로 pub)
pub enum MyEnum {
    Variant1,
    Variant2,
}
```

### use 문

```rust
// 모듈 사용
use std::collections::HashMap;

// 특정 아이템
use std::io::{self, Read};

// 모두 가져오기
use std::prelude::*;

// 재내보기 (re-export)
pub use std::collections::HashMap;
```

### 경로 (Paths)

```rust
// 절대 경로 (crate 루트부터)
use crate::cli::Cli;

// 상대 경로 (현재 모듈부터)
use super::parent_function;
use sibling_module::function;

// self 사용 (현재 모듈)
use self::internal_function;
```

## 트레이트 (Traits)와 스코프

### 트레이트 임포트

```rust
// 트레이트가 스코프에 있어야 메서드 사용 가능
use std::fmt::Display;

fn print_item<T: Display>(item: T) {
    println!("{}", item); // Display 트레이트 필요
}
```

### 리팩토링 시의 문제와 해결

**문제:**
```rust
// cli.rs
use clap::Parser;

#[derive(Parser)]
pub struct Cli { ... }

// main.rs
use notion_cli::cli::Cli;

fn main() {
    let cli = Cli::parse();  // 에러! Parser 트레이트가 스코프에 없음
}
```

**해결 1: main.rs에서 트레이트 임포트**
```rust
use notion_cli::cli::{Cli, Parser};  // Parser 트레이트 임포트
```

**해결 2: cli.rs에서 트레이트 노출**
```rust
// cli.rs
pub use clap::Parser;  // 퍼블릭으로 재내보기

// main.rs
use notion_cli::cli::{Cli, Parser};
```

## 라이브러리 vs 바이너리

### 라이브러리 (Library)

- `src/lib.rs`에 정의
- 다른 프로젝트에서 재사용 가능
- `use my_crate::`로 임포트
- 유닛 테스트 작성 용이

```bash
# 라이브러리만 빌드
cargo build --lib

# 라이브러리 테스트
cargo test --lib
```

### 바이너리 (Binary)

- `src/main.rs`에 정의
- 실행 가능한 프로그램
- `cargo run`으로 실행
- 라이브러리 기능 사용

```bash
# 바이너리만 빌드
cargo build --bin notion-cli

# 바이너리 실행
cargo run --bin notion-cli
```

### 동시에 사용

```toml
[lib]
name = "my_lib"
path = "src/lib.rs"

[[bin]]
name = "my_app"
path = "src/main.rs"
```

## Best Practices

### 1. 단일 책임 원칙

각 모듈은 하나의 책임만 가져야 합니다:

- `models.rs`: 데이터 구조
- `cli.rs`: CLI 정의
- `client.rs`: API 통신
- `main.rs`: 애플리케이션 진입점

### 2. pub 사용 최소화

기본적으로 프라이빗, 필요한 경우만 퍼블릭:

```rust
// 나쁜 예
pub struct InternalDetails { ... }

// 좋은 예
pub struct PublicAPI {
    pub name: String,
    internal: InternalDetails,
}
```

### 3. 명확한 공개 API

`lib.rs`에서 공개 API를 명확히 정의:

```rust
// lib.rs
pub mod cli;
pub mod client;
pub mod models;

// 재내보기로 깔끔한 API
pub use cli::Cli;
pub use client::NotionClient;
pub use models::NotionPage;
```

### 4. 모듈 크기 유지

각 파일은 너무 크지 않게 유지 (200-300 라인 이하 권장)

### 5. 순환 의존 피하기

```rust
// 나쁜 예
mod a {
    use crate::b::B;  // a가 b에 의존
}

mod b {
    use crate::a::A;  // b가 a에 의존 -> 순환!
}
```

## 테스트 가능성

### 모듈 단위 테스트

```rust
// src/client.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_creation() {
        let client = NotionClient::new("test_key".to_string());
        assert!(true);  // 클라이언트 생성 성공
    }
}
```

### 통합 테스트

```rust
// tests/integration_test.rs
use notion_cli::NotionClient;

#[tokio::test]
async fn test_full_workflow() {
    // 전체 워크플로우 테스트
}
```

## 요약

1. **책임 분리**: 각 모듈이 명확한 책임을 가짐
2. **가독성 향상**: 코드가 이해하기 쉬움
3. **테스트 용이**: 모듈별 테스트 가능
4. **재사용성**: 라이브러리로 다른 프로젝트에서 사용 가능
5. **유지보수**: 기능 추가/수정이 쉬움

이 구조는 Rust 프로젝트의 표준 Best Practice이며, 학습 후 실제 프로젝트에서 적용할 수 있습니다.