# Rust Notion CLI - Learning Guide

## 프로젝트 개요

이 프로젝트는 Rust로 작성된 Notion CLI 도구입니다. 학습용 저장소이지만, 현재 코드는 실제로 페이지를 읽고 쓰는 데 필요한 최소 기능을 갖춘 1차 릴리스를 목표로 합니다.

현재 범위:

- `list`: 공유된 페이지 목록 조회
- `search`: 키워드 기반 페이지 검색
- `get`: 페이지 메타데이터 확인
- `read`: 페이지 블록 내용을 텍스트로 읽기
- `create`: 부모 페이지 아래 새 페이지 생성
- `append`: 기존 페이지에 문단 블록 추가

## 프로젝트 구조

```text
notion-rs/
├── Cargo.toml
├── README.md
├── QUICK_START.md
├── LEARNING_GUIDE.md
├── REFACTORING_GUIDE.md
├── NODEJS_VS_RUST.md
├── agent.md
├── .env.example
└── src/
    ├── main.rs
    ├── lib.rs
    ├── cli.rs
    ├── config.rs
    ├── client.rs
    ├── output.rs
    ├── models.rs
    └── notion/
        ├── mod.rs
        ├── parser.rs
        └── requests.rs
```

### 각 파일의 책임

- `src/cli.rs`: CLI 명령과 인자 정의
- `src/config.rs`: 환경변수와 앱 설정
- `src/client.rs`: Notion API 호출 흐름과 HTTP 전송
- `src/notion/parser.rs`: Notion 응답 JSON을 내부 모델로 변환
- `src/notion/requests.rs`: Notion 요청 body 생성
- `src/output.rs`: 터미널 출력 포맷팅
- `src/models.rs`: 외부 출력에 사용하는 페이지/블록 모델
- `src/main.rs`: 명령 분기와 모듈 조립
- `src/lib.rs`: 라이브러리 재노출

## 의존성

```toml
[dependencies]
clap = { version = "4.5", features = ["derive", "env"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
anyhow = "1.0"
```

핵심 역할:

- `clap`: 명령줄 인터페이스 정의
- `reqwest`: HTTP 클라이언트
- `serde`, `serde_json`: JSON 처리
- `tokio`: 비동기 런타임
- `anyhow`: 실용적인 에러 전파

## CLI 설계

```rust
#[derive(Subcommand)]
enum Commands {
    List { limit: Option<u32> },
    Get { page_id: String, json: bool },
    Read { page_id: String, max_depth: u8 },
    Search { query: String, limit: Option<u32> },
    Create { title: String, parent_page_id: String, content: Option<String> },
    Append { page_id: String, content: String },
}
```

이 구조에서 중요한 점:

- `clap` derive 매크로로 CLI 정의와 파서를 합친다.
- `Option<T>`로 선택 인자를 자연스럽게 표현한다.
- `NOTION_PARENT_PAGE_ID`는 `create` 명령에서 환경변수로도 받을 수 있다.
- `limit`는 1 이상으로 제한해 잘못된 입력을 CLI 단계에서 막는다.

## 데이터 모델

```rust
pub struct NotionPage {
    pub id: String,
    pub created_time: String,
    pub last_edited_time: String,
    pub title: String,
    pub url: String,
    pub parent_kind: String,
}

pub struct NotionBlock {
    pub id: String,
    pub block_type: String,
    pub text: String,
    pub has_children: bool,
    pub checked: bool,
    pub children: Vec<NotionBlock>,
}
```

설계 포인트:

- API 전체 응답을 그대로 모델링하지 않고, CLI 출력에 필요한 필드만 남긴다.
- 페이지와 블록 모두 "가벼운 뷰 모델" 역할을 한다.
- `children`을 포함해 `read` 명령에서 중첩 블록을 표현할 수 있다.

## HTTP 클라이언트 설계

`NotionClient`는 이제 HTTP 흐름 중심 역할을 가진다.

1. 공통 헤더와 인증을 설정한다.
2. Notion API를 호출한다.
3. 페이지네이션과 재귀 블록 조회 흐름을 관리한다.

현재 중요한 구현 포인트:

- API 버전은 `2026-03-11`
- 401, 403, 404, 429 에 대해 힌트가 있는 에러 메시지 제공
- `search`와 블록 읽기에서 페이지네이션 처리
- 응답 파싱은 `notion/parser.rs`, 요청 body 생성은 `notion/requests.rs`로 분리
- 페이지 제목은 특정 속성 이름이 아니라 `type == "title"` 속성을 스캔해서 추출

## 비동기와 재귀

`read` 명령은 블록 트리를 재귀적으로 읽습니다. Rust에서는 재귀 `async fn`가 그대로는 컴파일되지 않기 때문에, 재귀 호출 지점에서 `Box::pin(...)`으로 future를 박싱해야 합니다.

이 부분은 Rust 학습 포인트로 가치가 큽니다:

- 비동기 함수는 내부적으로 익명 future 타입을 만든다.
- 재귀 호출은 future 크기를 무한하게 만들 수 있다.
- 따라서 명시적인 간접화가 필요하다.

## JSON 파싱 전략

초기 버전의 흔한 실수는 페이지 제목을 `properties.Name.title`로 하드코딩하는 것입니다. 현재 버전은 다음 전략을 씁니다:

1. `properties` 객체를 순회한다.
2. `type == "title"`인 속성을 찾는다.
3. `plain_text`를 합쳐 제목을 만든다.
4. 제목이 없으면 `Untitled`로 대체한다.

이 방식이 더 견고한 이유:

- 데이터베이스마다 제목 속성 이름이 다를 수 있다.
- 일반 페이지와 데이터베이스 하위 페이지를 모두 다룰 수 있다.

## 쓰기 기능 설계

`create`와 `append`는 현재 문단(paragraph) 블록만 지원합니다.

이 선택은 의도적입니다:

- v1 범위를 작게 유지한다.
- Notion 블록 스키마 복잡도를 억제한다.
- 테스트와 문서화를 단순하게 만든다.

본문 문자열은 빈 줄(`\n\n`) 기준으로 나누어 여러 paragraph 블록으로 변환합니다.

## 테스트 전략

현재는 네트워크 없는 단위 테스트 중심입니다.

포함된 테스트:

- 데이터베이스 스타일 제목 파싱
- 일반 페이지 제목 파싱
- 문단 블록 생성 분리 로직
- `to_do` 블록 파싱

실행 명령:

```bash
cargo fmt
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## 다음에 확장할 수 있는 주제

- 데이터베이스/데이터 소스 조회 및 쿼리
- 더 많은 블록 타입 렌더링
- 파일 입력 기반 create/append
- HTTP mocking 기반 통합 테스트
- 구조화된 JSON 출력 확장

## 정리

이 프로젝트는 Rust 입문 예제를 넘어서, 다음을 한 번에 연습할 수 있는 작은 실전 저장소입니다:

- 모듈 분리
- 비동기 HTTP 호출
- JSON 파싱
- CLI 설계
- 실용적 에러 처리
- 테스트와 린트 기반 마감 습관
