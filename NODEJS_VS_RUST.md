# Node.js vs Rust 비교 가이드

이 문서는 Node.js 개발자가 Rust를 쉽게 이해할 수 있도록 설치, 실행, 빌드 과정을 비교합니다.

## 📦 패키지 매니저 비교

| 작업 | Node.js (npm/yarn) | Rust (cargo) |
|------|------------------|-------------|
| **설치** | npm, yarn, pnpm | cargo (Rust 설치 시 함께) |
| **프로젝트 생성** | `npm init` / `npm create vite@latest` | `cargo new` / `cargo init` |
| **의존성 추가** | `npm install express` | Cargo.toml에 추가 후 `cargo build` |
| **실행** | `node index.js` / `npm start` | `cargo run` |
| **빌드** | webpack, vite, tsc | `cargo build` |
| **테스트** | jest, mocha, vitest | `cargo test` |
| **Lint** | ESLint, Prettier | clippy, rustfmt |

---

## 🚀 설치

### Node.js
```bash
# macOS (Homebrew)
brew install node

# Windows
# nodejs.org에서 인스톨러 다운로드

# 버전 확인
node --version    # v20.x.x
npm --version     # 10.x.x

# nvm으로 여러 버전 관리
nvm install 20
nvm use 20
```

### Rust
```bash
# 모든 플랫폼 (rustup)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 버전 확인
rustc --version    # 1.93.0
cargo --version    # 1.93.0

# rustup으로 여러 버전 관리
rustup install stable
rustup default stable
rustup install nightly
rustup override set nightly
```

### 차이점
- **Node.js**: node.js.org에서 직접 다운로드하거나 패키지 매니저로 설치
- **Rust**: rustup이라는 버전 관리 도구로 설치 (nvm과 유사)

---

## 📁 프로젝트 생성

### Node.js
```bash
# 기본 프로젝트
npm init -y

# 또는 프레임워크 템플릿 사용
npm create vite@latest my-app
npm create next-app@latest my-app
```

**생성되는 파일:**
```
my-app/
├── package.json          # 프로젝 설정 & 의존성
├── package-lock.json     # 의존성 버전 고정
├── node_modules/         # 설치된 의존성 (수천 개의 파일)
├── index.js             # 메인 파일
└── .env                # 환경변수
```

### Rust
```bash
# 기본 프로젝트
cargo new my-app --name my_app

# 또는 현재 디렉토리에서 초기화
cargo init --name my_app
```

**생성되는 파일:**
```
my-app/
├── Cargo.toml           # 프로젝트 설정 & 의존성
├── Cargo.lock           # 의존성 버전 고정
├── src/
│   └── main.rs        # 메인 파일
└── .gitignore         # Git 무시 파일
```

### 차이점
- **Node.js**: `node_modules/` 디렉토리에 수천 개의 파일
- **Rust**: 의존성은 `target/`에 컴파일됨 (소스 코드 없음)
- **Rust**: `src/` 폴더 안에 소스 코드가 들어감 (규칙)

---

## 📦 의존성 관리

### Node.js (package.json)
```json
{
  "name": "my-app",
  "version": "1.0.0",
  "dependencies": {
    "express": "^4.18.0",
    "axios": "^1.6.0"
  },
  "devDependencies": {
    "typescript": "^5.0.0",
    "jest": "^29.0.0"
  },
  "scripts": {
    "start": "node index.js",
    "build": "tsc",
    "test": "jest"
  }
}
```

```bash
# 의존성 추가
npm install express axios

# 개발 의존성 추가
npm install -D typescript jest

# 버전 업데이트
npm update

# package-lock.json 업데이트
npm install
```

### Rust (Cargo.toml)
```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2021"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }

[dev-dependencies]
tokio-test = "0.4"
```

```bash
# 의존성 추가 (Cargo.toml에 직접 작성 후)
cargo build

# 또는 crates.io에서 검색 후 추가
cargo search tokio

# Cargo.lock 업데이트
cargo build

# 의존성 업데이트
cargo update
```

### 차이점
- **Node.js**: `npm install` 명령어로 자동 추가
- **Rust**: Cargo.toml에 직접 작성 후 `cargo build`로 자동 설치
- **Node.js**: dependencies/devDependencies 분리
- **Rust**: [dependencies]/[dev-dependencies] 분리 (비슷함)

---

## 🏃 실행

### Node.js
```bash
# 직접 실행
node index.js

# package.json 스크립트 실행
npm start
npm run dev
npm run build

# TypeScript 실행
tsx index.ts
# 또는 컴파일 후 실행
tsc && node dist/index.js
```

### Rust
```bash
# 개발 빌드 후 실행
cargo run

# 릴리스 빌드 후 실행
cargo build --release
./target/release/my_app

# 특정 바이너리 실행
cargo run --bin my_app

# 인자 전달
cargo run -- --help
cargo run -- arg1 arg2
```

### 차이점
- **Node.js**: 인터프리터로 바로 실행 (컴파일 불필요)
- **Rust**: 항상 컴파일 후 실행 (비동기/컴파일 언어)
- **Rust**: `cargo run` = 빌드 + 실행 한 번에

---

## 🔨 빌드

### Node.js
```bash
# JavaScript (빌드 불필요)
# 바로 실행 가능

# TypeScript 컴파일
tsc
# 또는
npx tsc

# 번들링 (webpack, vite, rollup)
npm run build
# dist/ 또는 build/ 폴더에 결과물

# 최적화
npm run build -- --prod
```

**빌드 결과:**
```
dist/
├── index.js           # 번들된 JS 파일
├── index.js.map       # 소스맵 (디버깅용)
└── assets/
    └── main.css       # CSS (프론트엔드)
```

### Rust
```bash
# 디버그 빌드
cargo build
# target/debug/my_app

# 릴리스 빌드 (최적화)
cargo build --release
# target/release/my_app

# 라이브러리만 빌드
cargo build --lib

# 특정 타겟 빌드
cargo build --target aarch64-apple-darwin
```

**빌드 결과:**
```
target/
├── debug/
│   └── my_app         # 디버그 바이너리
├── release/
│   └── my_app         # 최적화된 바이너리 (실행 속도 빠름)
└── debug/
    ├── deps/          # 컴파일된 의존성
    └── build/         # 빌드 캐시
```

### 차이점
- **Node.js**: TypeScript → JavaScript, 번들러 → 단일 파일
- **Rust**: Rust → 네이티브 바이너리 (실행 파일)
- **Node.js**: 빌드 선택사항
- **Rust**: 항상 빌드 필요 (하지만 빠름: 컴파일러 최적화)

---

## 🧪 테스트

### Node.js (Jest)
```javascript
// index.test.js
const { add } = require('./index');

test('adds 1 + 2 to equal 3', () => {
  expect(add(1, 2)).toBe(3);
});

// 비동기 테스트
test('async function', async () => {
  const data = await fetchData();
  expect(data).toBe('result');
});
```

```bash
# 모든 테스트 실행
npm test

# 특정 파일만
npm test index.test.js

# 감시 모드
npm test -- --watch

# 커버리지
npm test -- --coverage
```

### Rust
```rust
// src/lib.rs 或 src/main.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(1, 2), 3);
    }

    #[tokio::test]
    async fn test_async() {
        let data = fetch_data().await.unwrap();
        assert_eq!(data, "result");
    }
}
```

```bash
# 모든 테스트 실행
cargo test

# 특정 테스트
cargo test test_add

# 출력 보기
cargo test -- --nocapture

# 병렬 실행 (기본)
cargo test --test-threads=1  # 단일 스레드
```

### 차이점
- **Node.js**: 별도 테스트 파일 (*test.js)
- **Rust**: 같은 파일 내에 `#[cfg(test)]`로 테스트 블록
- **Node.js**: `expect()` 문법
- **Rust**: `assert_eq!`, `assert!` 매크로

---

## 🔍 코드 스타일 & 린트

### Node.js
```json
// .eslintrc.js
{
  "extends": ["eslint:recommended", "prettier"]
}

// .prettierrc
{
  "semi": true,
  "singleQuote": true
}
```

```bash
# Lint
npm run lint
# 또는
npx eslint .

# Format
npm run format
# 또는
npx prettier --write .
```

### Rust
```toml
# .rustfmt.toml (선택사항)
max_width = 100
use_small_heuristics = "Off"
```

```bash
# Clippy (Lint)
cargo clippy

# Auto-fix
cargo clippy --fix

# Format
cargo fmt
```

### 차이점
- **Node.js**: ESLint + Prettier (별도 설정 필요)
- **Rust**: clippy + rustfmt (공식 도구, 기본 설정)
- **Rust**: 훨씬 더 엄격한 린트 (메모리 안전성 확인)

---

## 🔧 스크립트 & 명령어

### Node.js (package.json scripts)
```json
{
  "scripts": {
    "start": "node index.js",
    "dev": "nodemon index.js",
    "build": "tsc",
    "test": "jest",
    "lint": "eslint .",
    "format": "prettier --write ."
  }
}
```

```bash
npm run start
npm run dev
npm run build
```

### Rust (Cargo commands)
```bash
# 빌드
cargo build
cargo build --release

# 실행
cargo run
cargo run --release

# 테스트
cargo test

# 체크 (컴파일만, 빌드 안 함)
cargo check

# Doc 생성
cargo doc --open

# Clean (빌드 캐시 삭제)
cargo clean
```

### 차이점
- **Node.js**: `scripts`에 커스텀 명령어 정의
- **Rust**: `cargo` 기본 명령어로 대부분 가능
- **Rust**: `cargo check`로 빠른 컴파일 체크

---

## 🌍 환경변수

### Node.js
```bash
# .env 파일
API_KEY=secret_key
DATABASE_URL=postgres://localhost:5432/mydb
PORT=3000
```

```javascript
// index.js
require('dotenv').config();

const apiKey = process.env.API_KEY;
const port = process.env.PORT || 3000;
const dbUrl = process.env.DATABASE_URL;

if (!apiKey) {
  throw new Error('API_KEY is required');
}
```

```bash
# 환경변수 로드
npm install dotenv

# 환경변수 설정
export API_KEY=secret_key
```

### Rust
```bash
# .env 파일
API_KEY=secret_key
DATABASE_URL=postgres://localhost:5432/mydb
```

```rust
// main.rs
use std::env;

fn get_api_key() -> anyhow::Result<String> {
    env::var("API_KEY").map_err(|_| {
        anyhow::anyhow!("API_KEY environment variable not set")
    })
}

fn main() -> anyhow::Result<()> {
    let api_key = get_api_key()?;
    println!("API Key: {}", api_key);
    Ok(())
}
```

```bash
# 환경변수 설정
export API_KEY=secret_key

# 또는 .env 사용 (dotenv crate 필요)
cargo install dotenv-cli
dotenv -- cargo run
```

### 차이점
- **Node.js**: `dotenv` 패키지로 .env 파일 자동 로드
- **Rust**: `env::var()`로 직접 읽기 (dotenv 패키지 선택사항)
- **Rust**: 타입 안전한 에러 처리 (`Result`)

---

## ⚡ 비동기 프로그래밍

### Node.js (Promise/async-await)
```javascript
// Promise 기반
function fetchData() {
  return fetch('https://api.example.com')
    .then(response => response.json())
    .then(data => data.results)
    .catch(error => {
      console.error('Error:', error);
      throw error;
    });
}

// async/await
async function fetchData() {
  try {
    const response = await fetch('https://api.example.com');
    const data = await response.json();
    return data.results;
  } catch (error) {
    console.error('Error:', error);
    throw error;
  }
}

// 병렬 실행
async function fetchMultiple() {
  const [user, posts] = await Promise.all([
    fetchUser(1),
    fetchPosts(1)
  ]);
  return { user, posts };
}
```

### Rust (async-await)
```rust
use reqwest;

// async 함수
async fn fetch_data() -> anyhow::Result<Vec<String>> {
    let response = reqwest::get("https://api.example.com").await?;
    let data: serde_json::Value = response.json().await?;
    
    let results = data["results"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Invalid data"))?
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    Ok(results)
}

// 에러 처리
async fn fetch_data_safe() -> anyhow::Result<Vec<String>> {
    match fetch_data().await {
        Ok(data) => {
            println!("Success: {:?}", data);
            Ok(data)
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            Err(e)
        }
    }
}

// 병렬 실행
async fn fetch_multiple() -> anyhow::Result<(User, Posts)> {
    let (user, posts) = tokio::try_join!(
        fetch_user(1),
        fetch_posts(1)
    )?;
    
    Ok((user, posts))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let data = fetch_data().await?;
    println!("{:?}", data);
    Ok(())
}
```

### 차이점
- **Node.js**: 비동기 기본 (이벤트 루프)
- **Rust**: 명시적 async (tokio 런타임 필요)
- **Node.js**: `try-catch`로 에러 처리
- **Rust**: `Result<T, E>`와 `?` 연산자로 에러 처리
- **Node.js**: `Promise.all`
- **Rust**: `tokio::try_join!` 매크로

---

## 🛡️ 에러 처리

### Node.js (try-catch)
```javascript
// try-catch
try {
  const result = doSomething();
  console.log(result);
} catch (error) {
  console.error('Error:', error.message);
}

// Promise catch
doSomething()
  .then(result => console.log(result))
  .catch(error => console.error('Error:', error));

// 커스텀 에러
class ValidationError extends Error {
  constructor(message) {
    super(message);
    this.name = 'ValidationError';
  }
}

throw new ValidationError('Invalid input');
```

### Rust (Result/Option)
```rust
// Result<T, E> 타입
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// ? 연산자로 에러 전파
fn calculate() -> Result<i32, String> {
    let x = divide(10, 2)?;
    let y = divide(x, 5)?;
    Ok(y)
}

// match로 에러 처리
fn main() {
    match calculate() {
        Ok(result) => println!("Result: {}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}

// Option<T> 타입 (값이 있거나 없음)
fn find_user(id: u32) -> Option<User> {
    if id == 1 {
        Some(User::new("John"))
    } else {
        None
    }
}

// anyhow로 편리한 에러 처리
use anyhow::{Result, Context};

fn fetch_user(id: u32) -> Result<User> {
    let user = find_user(id)
        .context("User not found")?;
    Ok(user)
}
```

### 차이점
- **Node.js**: 예외(throw/catch)로 에러 처리
- **Rust**: `Result<T, E>`와 `Option<T>`로 타입 안전한 에러 처리
- **Node.js**: 런타임 에러 가능
- **Rust**: 컴파일 타임에 에러 체크

---

## 📦 모듈 시스템

### Node.js (CommonJS/ESM)
```javascript
// CommonJS (Node.js 기본)
const express = require('express');
const { Router } = require('express');
const myModule = require('./myModule');

module.exports = {
  myFunction,
  myValue: 42
};

// ES Modules (import/export)
import express from 'express';
import { Router } from 'express';
import myModule from './myModule';

export function myFunction() {}
export const myValue = 42;

// package.json에서 type 설정
{
  "type": "module"  // ESM 사용
}
```

### Rust (mod/use)
```rust
// lib.rs - 모듈 선언
pub mod cli;
pub mod client;
pub mod models;

// 재내보기 (re-export)
pub use cli::Cli;
pub use client::NotionClient;

// main.rs - 모듈 사용
use notion_cli::{Cli, NotionClient, Parser};

// 특정 아이템만 임포트
use std::collections::HashMap;
use std::io::{self, Read};

// 상대 경로
use super::parent_function;
use sibling_module::function;
```

### 차이점
- **Node.js**: `require()` / `import`
- **Rust**: `mod` / `use`
- **Node.js**: 파일 시스템 기반
- **Rust**: 명시적 모듈 선언 필요

---

## 🔍 디버깅

### Node.js
```javascript
// console.log
console.log('Debug:', variable);
console.table(data);

// debugger
debugger;

// VS Code 설정 (launch.json)
{
  "type": "node",
  "request": "launch",
  "program": "${workspaceFolder}/index.js"
}
```

### Rust
```rust
// println!, dbg! 매크로
println!("Debug: {:?}", variable);
dbg!(&variable);  // 파일명:라인번호: [variable] = 값

// VS Code 설정 (launch.json)
{
  "type": "lldb",
  "request": "launch",
  "program": "${workspaceFolder}/target/debug/my_app"
}
```

```bash
# 디버그 빌드
cargo build

# GDB/LLDB 사용
lldb target/debug/my_app
rust-lldb target/debug/my_app
```

### 차이점
- **Node.js**: 인터프리터라 디버깅 쉬움
- **Rust**: 네이티브 바이너리라 GDB/LLDB 사용

---

## 📊 성능 비교

| 작업 | Node.js | Rust | 비고 |
|------|---------|------|------|
| **실행 속도** | 느림 | 매우 빠름 | 10-100배 차이 |
| **메모리 사용** | 높음 | 낮음 | V8 오버헤드 |
| **시작 시간** | 빠름 | 느림 | JIT vs AOT |
| **CPU 사용** | 높음 | 낮음 | |
| **컴파일 시간** | 0초 | 1-10초 | |
| **개발 속도** | 빠름 | 느림 | 처음에는 |

---

## 🎯 언제 무엇을 사용해야 할까?

### Node.js를 선택할 때
- ✅ 빠르게 프로토타입 개발
- ✅ 웹 프론트엔드/백엔드 통합
- ✅ 실시간 통신 (Socket.io 등)
- ✅ 풍부한 npm 생태계 활용
- ✅ 팀이 JavaScript/TypeScript에 익숙할 때

### Rust를 선택할 때
- ✅ 고성능이 필요할 때 (수십만 req/sec)
- ✅ 메모리 효율성이 중요할 때
- ✅ CPU 집약적 작업
- ✅ 안정성과 안전성이 중요할 때
- ✅ 크로스 컴파일 (단일 바이너리 배포)

---

## 🚀 빠른 마이그레이션 팁

### Node.js → Rust

```javascript
// Node.js
const axios = require('axios');

async function fetchUser(id) {
  const response = await axios.get(`https://api.example.com/users/${id}`);
  return response.data;
}
```

```rust
// Rust
use reqwest;
use serde::Deserialize;

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
}

async fn fetch_user(id: u32) -> anyhow::Result<User> {
    let url = format!("https://api.example.com/users/{}", id);
    let user: User = reqwest::get(&url).await?.json().await?;
    Ok(user)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let user = fetch_user(1).await?;
    println!("User: {}", user.name);
    Ok(())
}
```

---

## 📚 추가 학습 리소스

- [Rust for Node.js Developers](https://www.rust-lang.org/what/nodejs-devs-love)
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)

---

## 💡 팁

1. **처음에는 `cargo check` 사용**: 빠른 컴파일 체크
2. **`cargo watch` 사용**: 파일 변경 시 자동 빌드 (nodemon과 유사)
   ```bash
   cargo install cargo-watch
   cargo watch -x run
   ```
3. **IDE 사용**: VS Code + rust-analyzer 확장 (Prettier/ESLint와 유사)
4. **`cargo expand`**: 매크로 확장 결과 보기
5. **`cargo tree`**: 의존성 트리 보기 (npm ls와 유사)
6. **`cargo outdated`**: 업데이트 가능한 의존성 확인 (npm outdated와 유사)

이 가이드를 통해 Node.js 경험을 Rust로 쉽게 전환할 수 있습니다! 🎉
