# 빠른 시작 가이드 (Quick Start Guide)

이 프로젝트의 현재 목표는 "작지만 실제로 쓸 수 있는 Notion 페이지 CLI"입니다.

## 설치

### 1. Rust 설치

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. 프로젝트 빌드

```bash
cargo build --release
```

## Notion API 설정

### 1. 통합(Integration) 생성

1. https://www.notion.so/my-integrations 방문
2. `+ New integration` 클릭
3. 이름 입력
4. 연결할 워크스페이스 선택
5. 생성된 토큰 복사

### 2. 페이지 공유 설정

1. Notion에서 CLI로 접근할 페이지 열기
2. 오른쪽 상단 `...` 메뉴 클릭
3. `Add connections` 선택
4. 방금 만든 통합 선택

### 3. 환경변수 설정

```bash
export NOTION_API_KEY=your_token_here
```

새 페이지를 자주 만들 페이지가 정해져 있다면:

```bash
export NOTION_PARENT_PAGE_ID=your_parent_page_id_here
```

영구적으로 설정하려면:

```bash
echo 'export NOTION_API_KEY=your_token_here' >> ~/.zshrc
echo 'export NOTION_PARENT_PAGE_ID=your_parent_page_id_here' >> ~/.zshrc
source ~/.zshrc
```

## 사용법

### 도움말 보기

```bash
./target/release/notion-cli --help
```

### 페이지 목록 보기

```bash
./target/release/notion-cli list
./target/release/notion-cli list --limit 5
```

### 페이지 검색

```bash
./target/release/notion-cli search "프로젝트"
./target/release/notion-cli search "회의" --limit 10
```

### 페이지 메타데이터 보기

```bash
./target/release/notion-cli get <page_id>
./target/release/notion-cli get <page_id> --json
```

### 페이지 본문 읽기

```bash
./target/release/notion-cli read <page_id>
./target/release/notion-cli read <page_id> --max-depth 3
```

### 페이지 생성

```bash
./target/release/notion-cli create "주간 회의록" --parent-page-id <page_id>
./target/release/notion-cli create "주간 회의록" --content $'안건\n\n후속 작업'
```

`NOTION_PARENT_PAGE_ID`가 설정되어 있으면 `--parent-page-id` 없이도 생성할 수 있습니다.

### 기존 페이지에 문단 추가

```bash
./target/release/notion-cli append <page_id> "후속 작업 정리"
./target/release/notion-cli append <page_id> $'첫 문단\n\n둘째 문단'
```

## 트러블슈팅

### `NOTION_API_KEY environment variable not set` 에러

환경변수가 설정되지 않았습니다.

```bash
export NOTION_API_KEY=your_token_here
```

### 403 또는 404 API 오류

1. 토큰이 올바른지 확인
2. 대상 페이지가 통합과 공유되어 있는지 확인
3. 통합 권한이 충분한지 확인

### 빌드 오류

```bash
cargo clean
cargo build --release
```

## 개발자용 명령어

```bash
cargo fmt
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## 다음 단계

1. `LEARNING_GUIDE.md` 읽기
2. 데이터베이스/데이터 소스 기능 설계
3. 블록 렌더링 확장
4. 통합 테스트 추가
5. `agent.md`를 기준으로 작업 원칙 유지
