# notion-rs agent notes

## 목적

- 이 저장소의 1차 목표는 "학습용이지만 바로 써볼 수 있는 Notion 페이지 CLI"다.
- 범위는 페이지 중심이다. 데이터베이스/데이터 소스 관리까지 한 번에 넓히지 않는다.
- 읽기(`list/search/get/read`)와 쓰기(`create/append`)를 안정적으로 제공하는 것이 우선이다.

## 현재 구조

- `src/cli.rs`: 모든 명령과 인자 정의
- `src/config.rs`: 환경변수와 앱 설정
- `src/client.rs`: Notion HTTP 호출, 페이지네이션, 재귀 블록 조회 흐름
- `src/notion/parser.rs`: 페이지/블록 응답 파싱
- `src/notion/requests.rs`: 검색/생성/추가 요청 body 생성
- `src/output.rs`: 터미널 출력 포맷팅
- `src/models.rs`: 외부 출력에 쓰는 가벼운 모델
- `src/main.rs`: CLI 라우팅과 모듈 조립

## 작업 원칙

- Notion API 버전은 현재 `2026-03-11`에 맞춘다.
- 페이지 제목은 특정 속성 이름(`Name`)에 하드코딩하지 말고 `type == "title"` 속성을 찾아 해석한다.
- 검색과 블록 읽기는 페이지네이션을 끝까지 따라간다.
- 새 쓰기 기능은 v1에서는 paragraph 중심으로 유지한다. 블록 타입 확장은 별도 단계로 분리한다.
- `cargo fmt`, `cargo test`, `cargo clippy --all-targets --all-features -- -D warnings`를 통과하지 못하면 완료로 보지 않는다.

## 남은 확장 후보

- database/data source 조회 및 쿼리
- block type 렌더링 확대
- 파일 입력 기반 append/create
- 네트워크 mocking을 포함한 통합 테스트
- structured output mode(`--json`)의 범위 확장

## 문서 구조

- `README.md`: 설치, 설정, 사용법, 릴리즈 한계
- `docs/LEARNING_GUIDE.md`: 현재 Rust 코드 구조와 학습 포인트
- `docs/NODEJS_VS_RUST.md`: Node.js 관점에서 보는 이 프로젝트의 Rust 구조
- `agent.md`: 작업 원칙, 구조 메모, 리뷰 체크리스트

## 리뷰 체크리스트

- 실제 Notion API 응답이 100개를 넘을 때 잘리지 않는가
- 403/404/429 오류가 사용자가 이해할 수 있는 메시지로 보이는가
- `create`에서 부모 페이지 ID를 명시하거나 `NOTION_PARENT_PAGE_ID`로 대체할 수 있는가
- 문서의 명령 예시가 현재 CLI와 정확히 일치하는가
