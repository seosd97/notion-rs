# Rust Notion CLI - Learning Guide

## 프로젝트 개요

이 프로젝트는 Rust로 작성된 기본적인 Notion CLI 도구입니다. Rust 학습 목적으로 만들어졌으며, 실제 Notion API와 통신하여 페이지를 조회하고 검색할 수 있습니다.

## 프로젝트 구조

```
notion-rs/
├── Cargo.toml             # 프로젝트 설정 및 의존성 관리
├── README.md              # 사용법 설명
├── QUICK_START.md         # 빠른 시작 가이드
├── LEARNING_GUIDE.md      # 상세 학습 가이드 (이 문서)
├── REFACTORING_GUIDE.md   # 리팩토링 가이드
├── .env.example           # 환경변수 예시
├── .gitignore             # Git 무시 파일
└── src/
    ├── main.rs            # 애플리케이션 진입점 (63 라인)
    ├── lib.rs             # 라이브러리 공개 인터페이스 (7 라인)
    ├── cli.rs             # CLI 정의 (23 라인)
    ├── client.rs          # HTTP 클라이언트 (121 라인)
    └── models.rs          # 데이터 모델 (12 라인)
```

**모듈형 구조의 장점:**
- 명확한 책임 분리
- 높은 가독성
- 쉬운 테스트
- 라이브러리 재사용 가능
- 쉬운 유지보수

## 핵심 기능 설명

### 1. 의존성 관리 (Dependencies)

#### Cargo.toml

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }  # CLI 인자 파싱
reqwest = { version = "0.12", features = ["json"] } # HTTP 클라이언트
serde = { version = "1.0", features = ["derive"] } # 직렬화/역직렬화
serde_json = "1.0"                                # JSON 처리
tokio = { version = "1.0", features = ["full"] }  # 비동기 런타임
anyhow = "1.0"                                     # 에러 처리
```

**의존성 설명:**
- **clap**: Command-line argument parser. `derive` feature를 사용하여 구조체에서 CLI 인터페이스를 자동으로 생성합니다.
- **reqwest**: HTTP 요청을 보내는 라이브러리. `json` feature는 JSON 처리를 지원합니다.
- **serde**: 데이터 직렬화/역직렬화 프레임워크. `derive` feature로 매크로를 사용할 수 있습니다.
- **serde_json**: JSON 데이터 구조체와 Rust 타입 간의 변환을 담당합니다.
- **tokio**: Rust의 비동기 런타임. `full` feature는 다양한 비동기 기능을 제공합니다.
- **anyhow**: 에러 처리를 간단하게 만들어주는 라이브러리.

### 2. CLI 구조 정의

#### Struct 및 Enum 사용

```rust
#[derive(Parser)]
#[command(name = "notion-cli")]
#[command(about = "A basic Notion CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    List { limit: Option<u32> },
    Get { page_id: String },
    Search { query: String },
}
```

**설명:**
- **#[derive(Parser)]**: clap의 매크로로, 구조체를 CLI 파서로 변환합니다.
- **struct Cli**: CLI의 최상위 구조체로, 하위 명령어를 포함합니다.
- **enum Commands**: 하위 명령어들을 정의합니다. Rust의 enum은 태그가 있는 유니온(union)입니다.

**Rust 학습 포인트:**
- **derive 매크로**: 컴파일 타임에 코드를 자동으로 생성합니다.
- **enum과 match**: Rust의 enum은 패턴 매칭과 함께 사용될 때 강력합니다.
- **Option<T>**: 값이 있거나 없을 수 있는 타입. `Option<u32>`는 limit이 선택사항임을 나타냅니다.

### 3. 데이터 모델링

```rust
#[derive(Debug, Serialize, Deserialize)]
struct NotionPage {
    id: String,
    #[serde(rename = "created_time")]
    created_time: String,
    #[serde(rename = "last_edited_time")]
    last_edited_time: String,
    #[serde(default)]
    title: String,
}
```

**설명:**
- **#[serde(rename = "...")]**: JSON 필드명과 Rust 구조체 필드명을 매핑합니다.
- **#[serde(default)]**: 필드가 없을 경우 기본값을 사용합니다.

**Rust 학습 포인트:**
- **struct**: 데이터를 그룹화하는 방법
- **trait**: `Debug`, `Serialize`, `Deserialize`는 트레이트(특성)의 예입니다.
- **속성(attribute)**: `#[]` 문법으로 컴파일러에 추가 정보를 제공합니다.

### 4. HTTP 클라이언트 구현

```rust
struct NotionClient {
    client: reqwest::Client,
}

impl NotionClient {
    fn new(api_key: String) -> Self {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            "Authorization",
            header::HeaderValue::from_str(&format!("Bearer {}", api_key)).unwrap(),
        );
        
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        NotionClient { client }
    }
}
```

**설명:**
- **impl**: 구현 블록. 메서드를 정의합니다.
- **Self**: 현재 타입을 나타냅니다.
- **unwrap()**: Result나 Option에서 값을 추출합니다. 실패 시 패닉(panic)이 발생합니다.

**Rust 학습 포인트:**
- **impl 블록**: 타입에 메서드를 추가하는 방법
- **빌더 패턴**: 복잡한 객체를 단계별로 구성하는 패턴
- **unwrap()**: 에러 처리의 가장 간단한 방법 (프로덕션 코드에서는 피해야 함)

### 5. 비동기 메서드

```rust
async fn list_pages(&self, limit: Option<u32>) -> anyhow::Result<Vec<NotionPage>> {
    let url = "https://api.notion.com/v1/search".to_string();
    
    let body = serde_json::json!({
        "filter": {
            "property": "object",
            "value": "page"
        }
    });

    let response = self.client.post(&url).json(&body).send().await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        return Err(anyhow::anyhow!("API error: {}", error_text));
    }

    let notion_response: NotionResponse = response.json().await?;
    
    let pages: Vec<NotionPage> = notion_response.results
        .into_iter()
        .filter_map(|page| {
            // JSON 파싱 로직
        })
        .collect();

    Ok(pages)
}
```

**설명:**
- **async fn**: 비동기 함수
- **await**: 비동기 작업이 완료될 때까지 기다립니다.
- **Result<T, E>**: 성공(T) 또는 실패(E)를 나타내는 타입
- **? 연산자**: 에러가 있으면 즉시 반환합니다.

**Rust 학습 포인트:**
- **async/await**: 비동기 프로그래밍의 핵심
- **Result 타입**: Rust의 에러 처리 방식
- **? 연산자**: 에러 전파를 간소화하는 문법
- **이터레터**: `into_iter()`, `filter_map()`, `collect()`는 함수형 프로그래밍 패턴

### 6. JSON 처리와 패턴 매칭

```rust
let pages: Vec<NotionPage> = notion_response.results
    .into_iter()
    .filter_map(|page| {
        let id = page.get("id")?.as_str()?.to_string();
        
        let title = page
            .get("properties")
            .and_then(|props| props.get("Name"))
            .and_then(|name| name.get("title"))
            .and_then(|title_array| title_array.as_array())
            .and_then(|arr| arr.first())
            .and_then(|first| first.get("plain_text"))
            .and_then(|text| text.as_str())
            .unwrap_or("Untitled")
            .to_string();

        Some(NotionPage {
            id,
            created_time,
            last_edited_time,
            title,
        })
    })
    .collect();
```

**설명:**
- **filter_map**: 필터링과 매핑을 동시에 수행합니다.
- **and_then()**: Option이나 Result 체이닝
- **unwrap_or()**: 기본값 제공

**Rust 학습 포인트:**
- **Option 체이닝**: 여러 단계의 옵셔널 값 처리
- **함수형 프로그래밍**: 이터레터 메서드 사용
- **메서드 체이닝**: 여러 메서드를 연결하여 호출

### 7. 에러 처리

```rust
fn get_api_key() -> anyhow::Result<String> {
    env::var("NOTION_API_KEY").map_err(|_| {
        anyhow::anyhow!(
            "NOTION_API_KEY environment variable not set. Please set it with: export NOTION_API_KEY=your_api_key"
        )
    })
}
```

**설명:**
- **map_err()**: 에러 타입을 변환합니다.
- **anyhow!**: 에러를 생성하는 매크로.

**Rust 학습 포인트:**
- **Result<T, E>**: 에러 처리의 기본 타입
- **에러 변환**: 서로 다른 에러 타입 간의 변환
- **환경변수 접근**: `env::var()`

### 8. 메인 함수와 명령어 매칭

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let api_key = get_api_key()?;
    let client = NotionClient::new(api_key);

    match cli.command {
        Commands::List { limit } => {
            let pages = client.list_pages(limit).await?;
            // 출력 로직
        }
        Commands::Get { page_id } => {
            let page = client.get_page(&page_id).await?;
            // 출력 로직
        }
        Commands::Search { query } => {
            let pages = client.search(&query).await?;
            // 출력 로직
        }
    }

    Ok(())
}
```

**설명:**
- **#[tokio::main]**: 비동기 메인 함수
- **match**: 패턴 매칭을 통한 명령어 분기

**Rust 학습 포인트:**
- **async main**: 비동기 런타임 사용
- **match 표현식**: 모든 가능한 경우를 처리
- **소유권(Ownership)**: `&` 참조자 사용으로 소유권 이동 방지

## Rust 핵심 개념 정리

### 1. 소유권 (Ownership)

Rust의 가장 중요한 개념입니다.
- 각 값은 소유자(owner)가 하나입니다.
- 소유자가 범위를 벗어나면 값은 드롭됩니다.
- `&` (참조자)를 사용하여 소유권을 이전하지 않고 빌릴 수 있습니다.

### 2. 에러 처리

Rust는 예외(exception) 대신 `Result<T, E>` 타입을 사용합니다.
- `Result<T, E>`: 성공(T) 또는 실패(E)
- `Option<T>`: 값이 있거나(None) 없음
- `?` 연산자: 에러 전파

### 3. 패턴 매칭

`match` 표현식을 사용하여 다양한 패턴을 처리할 수 있습니다.
```rust
match value {
    Pattern1 => { /* ... */ }
    Pattern2 => { /* ... */ }
    _ => { /* 기본 경우 */ }
}
```

### 4. 트레이트 (Traits)

공통 동작을 정의하는 인터페이스입니다.
- `Debug`: 디버깅 출력 지원
- `Serialize`, `Deserialize`: 직렬화 지원
- `Parser`, `Subcommand`: CLI 기능

### 5. 제네릭 (Generics)

타입 파라미터를 사용하여 재사용 가능한 코드를 작성합니다.
```rust
fn generic_function<T>(value: T) -> T {
    value
}
```

### 6. 비동기 프로그래밍

`async`/`await` 구문을 사용하여 비동기 작업을 수행합니다.
```rust
async fn async_function() -> Result<String, Error> {
    let response = client.get(url).send().await?;
    Ok(response.text().await?)
}
```

## 사용 예시

### 1. 빌드

```bash
cargo build --release
```

### 2. 환경변수 설정

```bash
export NOTION_API_KEY=your_api_key_here
```

### 3. 실행

```bash
# 페이지 목록 조회
./target/release/notion-cli list

# 페이지 상세 조회
./target/release/notion-cli get <page_id>

# 페이지 검색
./target/release/notion-cli search "query"
```

## 추가 학습 리소스

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Tokio Documentation](https://tokio.rs/)
- [Clap Documentation](https://docs.rs/clap/)

## 개선 제안

이 프로젝트를 통해 학습한 후 다음 기능을 추가해 볼 수 있습니다:

1. 페이지 생성 기능
2. 페이지 내용 수정 기능
3. 더 많은 필터링 옵션
4. 설정 파일 지원 (API 키 관리)
5. 캐싱 기능
6. 더 나은 에러 메시지
7. 테스트 코드 추가
8. 로깅 기능
9. 색상 출력 (colored crate 사용)
10. 진행 표시기 (indicatif crate 사용)

---

## 리팩토링 및 코드 개선 패턴

이 프로젝트에서 적용한 실전 리팩토링 패턴들입니다.

### 1. 코드 중복 제거 (DRY 원칙)

**문제:** `list_pages`와 `search` 메서드에서 페이지 파싱 로직이 중복됨

```rust
// 중복되는 코드
let pages: Vec<NotionPage> = results
    .into_iter()
    .filter_map(|page| {
        let id = page.get("id")?.as_str()?.to_string();
        // ... 반복되는 로직
    })
    .collect();
```

**해결:** 별도의 헬퍼 함수로 분리

```rust
// client.rs
fn parse_page(page: &serde_json::Value) -> Option<NotionPage> {
    let id = page.get("id")?.as_str()?.to_string();
    // ... 파싱 로직
}

async fn search_api(&self, body: serde_json::Value) -> anyhow::Result<Vec<NotionPage>> {
    // ...
    let pages: Vec<NotionPage> = results
        .iter()
        .filter_map(parse_page)  // 클로저 대신 함수 직접 전달
        .collect();
    Ok(pages)
}
```

**학습 포인트:**
- **함수 추출 (Extract Function)**: 반복되는 로직을 별도 함수로 분리
- **참조자 사용**: `&serde_json::Value`로 소유권 이동 방지
- **함수 직접 전달**: 클로저 대신 `parse_page` 함수 직접 사용 (clippy 제안)

### 2. 헬퍼 함수로 출력 로직 분리

**문제:** main.rs에서 출력 로직이 중복됨

```rust
// main.rs - 반복되는 출력 로직
if pages.is_empty() {
    println!("No pages found.");
} else {
    println!("Found {} page(s):", pages.len());
    // ...
}
```

**해결:** 별도의 헬퍼 함수로 분리

```rust
// main.rs
fn print_pages(pages: &[notion_cli::NotionPage]) {
    if pages.is_empty() {
        println!("No pages found.");
        return;
    }
    println!("Found {} page(s):", pages.len());
    // ...
}
```

**학습 포인트:**
- **슬라이스**: `&[NotionPage]`로 참조 전달
- **조기 반환**: `return`으로 가독성 향상
- **조건문 대신 함수 분리**: 복잡한 로직을 함수로 추출

### 3. 불필요한 타입 제거

**문제:** `NotionResponse`와 `SearchResponse`가 거의 동일한 구조

```rust
// models.rs - 불필요한 중복
#[derive(Debug, Serialize, Deserialize)]
pub struct NotionResponse {
    pub results: Vec<serde_json::Value>,
    pub has_more: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<serde_json::Value>,
}
```

**해결:** 직접 `serde_json::Value` 사용

```rust
// client.rs - 직접 JSON 처리
let json: serde_json::Value = response.json().await?;
let results = json["results"].as_array().ok_or_else(|| {
    anyhow::anyhow!("Invalid response: results field missing")
})?;
```

**학습 포인트:**
- **동적 타이핑**: 복잡한 JSON 구조를 `serde_json::Value`로 처리
- **에러 처리**: `ok_or_else()`로 Result 변환
- **최소한의 모델**: 꼭 필요한 구조체만 정의

### 4. 에러 처리 개선

**문제:** 수명(lifetime) 문제로 임시 값 참조 오류

```rust
// 에러 발생 코드
let results = json["results"].as_array().unwrap_or(&vec![]);
//                                            ^^^ 임시 벡터가 바로 해제됨
```

**해결:** 명시적 에러 처리

```rust
let results = json["results"].as_array().ok_or_else(|| {
    anyhow::anyhow!("Invalid response: results field missing")
})?;
```

**학습 포인트:**
- **수명(lifetime)**: 임시 값의 수명 이해
- **unwrap() 대신 명시적 에러**: 프로덕션 코드에서 `unwrap()` 피하기
- **ok_or_else()**: `Option`을 `Result`로 변환

### 5. 불필요한 클로저 제거 (Clippy)

**문제:** identity 클로저 사용

```rust
.filter_map(|page| parse_page(page))
//         ^^^^^^^^^^^^^^^^^^^^^^^^^ 클로저가 필요 없음
```

**해결:** 함수 직접 전달

```rust
.filter_map(parse_page)
```

**학습 포인트:**
- **Clippy**: Rust 린터로 코드 품질 개선
- **함수 포인터**: 클로저 대신 함수 직접 전달 가능
- **간단한 코드가 최고**: 불필요한 추상화 피하기

---

## 실전 코드 리뷰 체크리스트

이 프로젝트를 리뷰한 후 나온 개선사항들입니다:

- [x] 코드 중복 제거 (헬퍼 함수 분리)
- [x] 불필요한 타입 제거 (간결한 모델)
- [x] 에러 처리 개선 (unwrap() 피하기)
- [x] 불필요한 클로저 제거 (함수 직접 전달)
- [x] 출력 로직 분리 (헬퍼 함수)
- [x] 모듈형 구조 적용 (책임 분리)
- [x] 명확한 공개 API (lib.rs)
- [x] Clippy 경고 해결

## 최종 결과

### 코드 메트릭

| 파일 | 리팩토링 전 | 리팩토링 후 | 개선 |
|------|----------|----------|------|
| **총 라인** | 251 (1개 파일) | 226 (5개 파일) | ✅ 10% 감소 |
| **client.rs** | 156 | 121 | ✅ 22% 감소 |
| **models.rs** | 25 | 12 | ✅ 52% 감소 |
| **main.rs** | 251 | 63 | ✅ 75% 감소 |
| **가독성** | 낮음 | 높음 | ✅ 모듈화 |
| **유지보수성** | 어려움 | 쉬움 | ✅ 책임 분리 |

### 학습 요약

이 프로젝트를 통해 학습한 실전 Rust 개발 패턴:

1. **모듈 시스템**: 명확한 책임 분리
2. **코드 중복 제거**: 헬퍼 함수 추출
3. **에러 처리**: 명시적 에러 처리
4. **함수형 프로그래밍**: 이터레터와 함수 직접 전달
5. **라이브러리 & 바이너리**: 재사용 가능한 코드 구조
6. **클린 코드**: 불필요한 추상화 피하기
7. **자동화**: Clippy와 rustfmt 사용

이 패턴들은 실제 프로덕션 환경에서도 그대로 적용할 수 있는 Best Practice입니다!