# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 프로젝트

"1초 맞추기" 웹 게임. 패드를 눌러 시작하고, 1초가 지났다고 느낄 때 다시 누른다. 1000ms와의 오차로 등급을 매기고, 최고 기록(최소 절대 오차)은 브라우저 localStorage(`one-second:best-error-ms`)에 저장한다. 현재 범위는 싱글 플레이만이며 서버에 저장하는 상태는 없다.

스택: Leptos 0.8 (SSR + hydration) + axum 0.8. 빌드 도구는 cargo-leptos.

배포: GitHub Pages (https://yeongkyo1997.github.io/one-second/). `main`에 push하면 `.github/workflows/pages.yml`이 `scripts/build-static.sh`로 정적 사이트를 만들어 올린다. 릴리스 서버를 잠깐 띄워 `/`를 `index.html`로 한 번 렌더링하고, `target/site/pkg`와 함께 올리는 방식이다. 그래서 서버 함수(`#[server]`)나 요청마다 달라지는 SSR은 배포본에서 동작하지 않는다. 리더보드처럼 서버가 필요해지면 배포 방식부터 바꿔야 한다.

## 명령

```sh
cargo leptos watch          # 개발 서버 http://127.0.0.1:3000 (변경 시 재빌드 + 자동 새로고침, reload 포트 3001)
cargo leptos build          # 서버 바이너리 + WASM 번들을 target/site 아래로 빌드
cargo leptos build --release
cargo test --lib            # 게임 로직 단위 테스트 (feature 없이 호스트에서 실행)
cargo test --lib game::tests::grade_uses_absolute_error   # 테스트 하나만
cargo check --features ssr                                              # 서버 쪽 타입 체크
cargo check --lib --features hydrate --target wasm32-unknown-unknown    # 클라이언트 쪽 타입 체크
cargo clippy --features ssr
BASE_PATH=/one-second ./scripts/build-static.sh   # Pages와 같은 정적 빌드를 로컬에서 재현
```

cargo-leptos가 없으면 `cargo install cargo-leptos --locked`로 설치한다. wasm-bindgen CLI는 cargo-leptos가 Cargo.lock 버전에 맞춰 자동으로 내려받는다.

## 구조

하나의 크레이트가 두 번 컴파일된다. 설정은 `Cargo.toml`의 `[package.metadata.leptos]`에 있다.
- 서버: `bin` 타깃을 `ssr` feature로 빌드. `src/main.rs`가 axum 라우터에 Leptos 라우트를 붙이고 `target/site`의 정적 파일을 서빙한다.
- 클라이언트: `lib` 타깃을 `hydrate` feature로 `wasm32-unknown-unknown`용 빌드. `src/lib.rs`의 `hydrate()`가 SSR로 그린 HTML을 hydrate한다.

모듈 역할:
- `src/game.rs`: 순수 게임 로직. `Phase`(Idle → Running → Done) 상태 머신과 `Phase::press(now)` 전이, `Attempt`의 오차와 `Grade` 판정. 브라우저/Leptos에 의존하지 않으므로 규칙 변경과 테스트는 여기서 한다.
- `src/app.rs`: `shell`(HTML 문서), `App`(라우터), `GamePage`(UI). 브라우저 API는 `mod browser` 한 곳에 모았다. `hydrate`일 때는 `web_sys`로 `performance.now()`와 localStorage를 쓰고, 아닐 때(SSR)는 아무것도 하지 않는 스텁이 같은 시그니처를 제공한다.
- `BASE_PATH`(`app.rs`): Pages는 `/one-second/` 아래에서 서빙되므로 에셋 URL 앞에 붙는 접두사다. `option_env!`로 컴파일 시점에 굳으므로 서버와 WASM 빌드 모두 같은 값으로 빌드해야 한다. 로컬 개발에서는 비워 둔다. 페이지가 하나뿐이라 leptos_router는 쓰지 않는다. 라우터를 다시 넣으면 `<Router base=BASE_PATH>`가 필요하다.
- 3D 버튼: `public/models/button.glb`를 three.js로 `<canvas>`에 그린다. JS 소스는 `js/src/button3d.js`(`ButtonView` 클래스: `tap()`은 캡이 눌렸다 올라오는 애니메이션, `setActive(bool)`은 측정 중 발광)이다. 이걸 three.js와 함께 번들한 `js/button3d.js`를 커밋해 두고, `app.rs`의 `browser` 모듈이 `#[wasm_bindgen(module = "/js/button3d.js")]`로 가져온다. cargo-leptos가 `pkg/snippets/`로 복사하므로 CI에는 Node가 필요 없다. JS를 고치면 `cd js && npm install && npm run build`로 번들을 다시 만들어 함께 커밋한다. 판정에 쓰는 시각은 3D 렌더링과 무관하게 입력 이벤트 시점의 `performance.now()`다.
- 모델 원본은 `assets/button.blend`다. 오브젝트 이름 `ButtonCap`을 JS가 찾으므로 바꾸지 않는다. glTF로 내보낼 때 Draco 압축은 끈다(GLTFLoader에 DRACOLoader를 붙이지 않았다).
- `style/main.css`: cargo-leptos가 `/pkg/one-second.css`로 번들한다.

## 주의할 점

- 브라우저 전용 코드(`web_sys`, localStorage, 타이밍)는 `#[cfg(feature = "hydrate")]` 안에 둔다. `web-sys`는 `hydrate`에서만 켜지는 optional 의존성이라 cfg 없이 쓰면 SSR 빌드가 깨진다. 새 web-sys API를 쓰면 `Cargo.toml`의 web-sys `features` 목록에 추가해야 한다.
- 시간 측정은 `Date.now()`가 아니라 단조 증가하는 `performance.now()`를 쓴다. 입력은 `click`보다 지연이 적은 `pointerdown`과 window `keydown`으로 받는다. 어떤 키를 입력으로 칠지는 `game::is_play_key`가 정한다. 한 글자짜리 키만 받고, 이름 있는 특수키, Ctrl/Alt/Meta 조합, 키 반복, IME 조합 중 입력은 무시한다.
- localStorage 읽기는 `Effect` 안에서 한다(Effect는 클라이언트에서만 실행). 렌더 중에 읽으면 SSR HTML과 달라져 hydration 불일치가 난다.
- 측정 중에는 경과 시간을 화면에 보여주지 않는다. 그게 게임 규칙이다.
