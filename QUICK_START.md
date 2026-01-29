# 빠른 시작 가이드 (Quick Start Guide)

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
2. "+ New integration" 클릭
3. 이름 입력 (예: "Rust CLI")
4. 연결할 워크스페이스 선택
5. "Submit" 클릭
6. 생성된 "Internal Integration Token" 복사

### 2. 페이지 공유 설정

1. Notion에서 CLI로 접근할 페이지 열기
2. 오른쪽 상단 "..." 메뉴 클릭
3. "Add connections" 선택
4. 방금 생성한 통합 선택

### 3. 환경변수 설정

```bash
export NOTION_API_KEY=your_token_here
```

영구적으로 설정하려면:

```bash
echo 'export NOTION_API_KEY=your_token_here' >> ~/.zshrc
source ~/.zshrc
```

## 사용법

### 도움말 보기

```bash
./target/release/notion-cli --help
```

### 모든 페이지 목록 보기

```bash
./target/release/notion-cli list
```

### 특정 개수만큼 페이지 목록 보기

```bash
./target/release/notion-cli list --limit 5
```

### 특정 페이지 상세 보기

```bash
./target/release/notion-cli get <page_id>
```

페이지 ID는 목록 명령어로 확인할 수 있습니다.

### 페이지 검색

```bash
./target/release/notion-cli search "프로젝트"
```

## 트러블슈팅

### "NOTION_API_KEY environment variable not set" 에러

환경변수가 설정되지 않았습니다. 다시 설정해 보세요:

```bash
export NOTION_API_KEY=your_token_here
```

### API 오류 발생

1. 토큰이 올바른지 확인
2. 페이지에 통합이 연결되어 있는지 확인
3. 인터넷 연결 확인

### 빌드 오류

```bash
cargo clean
cargo build --release
```

## 개발자용 명령어

### 린트 체크

```bash
cargo clippy
```

### 코드 포맷팅

```bash
cargo fmt
```

### 테스트

```bash
cargo test
```

### 디버그 빌드

```bash
cargo build
./target/debug/notion-cli --help
```

## 다음 단계

이 프로젝트에 익숙해지면 다음을 시도해 보세요:

1. **LEARNING_GUIDE.md** 읽기 - Rust 개념 상세 설명
2. 새로운 기능 추가해 보기
3. 에러 처리 개선
4. 테스트 코드 작성
5. README의 "추가 학습 리소스" 참고