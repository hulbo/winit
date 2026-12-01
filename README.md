# winit — 모눈용 포크 (hulbo/winit)

이 저장소는 [모눈](https://github.com/hulbo/monun)(Rust로 만든 개인용 스프레드시트)이 쓰는 winit을 두는
포크입니다. 모눈의 안드로이드 앱을 삼성 덱스(DeX)에서 Windows판처럼 마우스로 쓰려고 만들었습니다.

> **브랜치:**
> - [`android-mouse`](https://github.com/hulbo/winit/tree/android-mouse): 모눈이 쓰는 코드입니다. 모눈은 이
>   브랜치의 커밋 `dafe478d`에 고정돼 있습니다. 그 뒤에 이 README를 넣은 커밋이 있지만 코드는 같습니다.
> - `master`: 포크할 때 받은 원본(storytold/winit)의 `master` 그대로이고, 이 README만 바꿨습니다.

## winit이 무엇인가

winit은 창을 만들고 관리하는 Rust 라이브러리입니다. 창을 띄우고, 창에서 생기는 이벤트(크기 바뀜, 키 누름,
마우스 움직임, 터치 등)를 앱에 넘깁니다. 화면에 그리는 일은 하지 않습니다. 그리기는 그 위의 다른 라이브러리가
맡습니다.

## 모눈과의 관계

모눈의 화면은 egui로 그리고, egui의 앱 틀인 eframe이 winit으로 창을 엽니다.

```
모눈 ─ eframe · egui-winit (storytold/egui 포크) ─ winit (이 포크)
```

- **Windows판:** 창, 키보드, 한글 입력기(IME), 마우스, 화면 배율(DPI)을 winit이 받습니다.
- **안드로이드 앱** (`apps/monun-android`): NativeActivity 안에서 화면과 터치 · 마우스 · 키 입력을 winit이
  받습니다. `android-native-activity` 기능으로 빌드합니다.

## 계보

```
rust-windowing/winit   태그 v0.30.13 (e9809ef5)          원본
 └ storytold/winit     craft/0.30.13의 커밋 a517b384     W1–W27: 입력기 · DPI · Wayland 클립보드 등
    └ hulbo/winit      android-mouse의 커밋 dafe478d     W48: 안드로이드 마우스 ← 모눈이 쓰는 것
```

- **storytold/winit:** storytold가 자신의 egui 앱들을 위해 winit 0.30.13에 수정을 얹은 포크입니다. 모눈은
  storytold의 egui 포크를 쓰므로 winit도 그 짝을 씁니다.
- **hulbo/winit (이 저장소):** hulbo 계정에는 storytold/winit에 푸시할 권한이 없습니다. 그래서 모눈에 필요한
  수정은 이 포크에 둡니다.

## 원본에서 바꾼 것: W48 안드로이드 마우스

원본 winit 0.30은 안드로이드의 포인터를 모두 터치(`Touch`)로 넘깁니다. 마우스의 호버 · 휠 · 버튼 이벤트는
버립니다(소스에 `// TODO mouse events`). 그래서 덱스에서 마우스를 쓰면 다음과 같이 됩니다.

- 끌면 범위가 선택되지 않고 화면이 스크롤됩니다.
- 휠, 오른쪽 클릭, 마우스를 올렸을 때의 반응(풍선 도움말 등)이 없습니다.
- Shift · Ctrl 같은 보조키가 이벤트에 실리지 않습니다.

모눈을 덱스에서 Windows판처럼 쓰려면 마우스가 마우스로 와야 해서 고쳤습니다.

| 입력 | 원본 · storytold | 이 포크 |
|---|---|---|
| 마우스 왼쪽 · 오른쪽 · 가운데 단추 | 터치(오른쪽 · 가운데 구분 없음) | `MouseInput` (이벤트의 단추 상태로 구분) |
| 마우스 움직임 · 올려놓기 | 버림 | `CursorMoved` · `CursorEntered` · `CursorLeft` |
| 휠(세로 · 가로) | 버림 | `MouseWheel` (`LineDelta`) |
| 터치패드 클릭 | 터치 | 마우스 누름 (두 손가락 밀기는 터치 그대로) |
| 마우스의 뒤로 · 앞으로 단추 | — | 안드로이드가 보내는 `KEYCODE_BACK` · `KEYCODE_FORWARD` 키로 받음 |
| Shift · Ctrl · Alt 등 보조키 | 실리지 않음 | 이벤트 바로 앞에 `ModifiersChanged` |
| 창이 포커스를 잃을 때 | — | 누르고 있던 키와 단추를 놓은 것으로 보냄 |
| 손가락 · 펜 | 터치 | 터치 그대로 |

- **고친 파일:**
  - `src/platform_impl/android/mod.rs`: 이벤트 변환
  - `src/platform_impl/android/mouse.rs`: 새 파일, 무엇을 마우스로 볼지 정하는 규칙
  - `src/platform_impl/android/keycodes.rs`: 보조키
  - `tests/pointer_patches.rs`: 이 수정이 그대로 있는지 확인하는 테스트
  - `PATCHES.md`: W48 행
- **커밋:** `e869a253`(마우스), `58c1c25e`(터치패드 클릭), 그리고 `PATCHES.md` 행 커밋 둘(`e913dd4c`, `dafe478d`).
- **옛 안드로이드:** 안드로이드 13(API 33)부터 있는 함수(`AMotionEvent_getActionButton`)는 쓰지 않습니다. 그래서
  그보다 옛 안드로이드에서도 라이브러리가 그대로 로드됩니다.
- **다른 플랫폼:** 안드로이드 쪽 코드만 바꿨습니다. Windows 등 다른 플랫폼의 동작은 storytold 포크와 같습니다.

## 모눈이 이 포크를 쓰는 방법

모눈 루트의 `Cargo.toml`이 작업 공간 전체의 winit을 이 포크의 커밋 하나로 바꿉니다.

```toml
[patch.crates-io]
winit = { git = "https://github.com/hulbo/winit.git", rev = "dafe478d48457b9f7795aa1b8763ae8e501b5b01" }
```

- **커밋에 고정:** 브랜치가 아니라 커밋(`rev`)에 고정합니다. `android-mouse`에 커밋을 더해도 모눈의 `rev`를
  바꾸기 전에는 모눈 빌드가 달라지지 않습니다.
- **Windows판도 같은 winit:** Windows판도 이 winit으로 빌드됩니다. W48은 안드로이드 코드만 바꾸므로 Windows
  동작은 그대로입니다.
- **안드로이드 앱의 의존성:** `apps/monun-android`는
  `winit = { version = "0.30", features = ["android-native-activity"] }`로 안드로이드 활동 타입(`AndroidApp`)을
  씁니다.

이 포크에 든 storytold의 수정(W1–W27) 가운데 모눈이 쓰는 플랫폼에 해당하는 것은 다음과 같습니다.

- **Windows:**
  - W1: 배율이 다른 모니터로 옮길 때의 창 크기
  - W3: 한글 조합 중 캐럿 위치
  - W4: 숨긴 최대화 창
  - W18 · W19: 입력기 캐럿과 입력기가 가져간 키
  - W24: 조합을 확정하지 않고 취소
- **Android:** W48

나머지(macOS, X11, Wayland)는 모눈이 쓰지 않는 플랫폼의 수정입니다. 전체 목록과 각 수정의 출처는
`android-mouse` 브랜치의 [PATCHES.md](https://github.com/hulbo/winit/blob/android-mouse/PATCHES.md)에 있습니다.

## 관리

- **storytold를 따라갈 때:** storytold/winit의 `craft/0.30.13`에 새 커밋이 있고 모눈이 그것을 받아야 할 때
  (storytold/egui 포크를 올릴 때 등) 다음 순서로 합니다.
  1. `android-mouse`를 그 커밋 위로 다시 얹습니다(rebase). README 커밋도 함께 옮깁니다.
  2. `PATCHES.md`의 W48 행 커밋 번호를 고칩니다.
  3. 모눈 `Cargo.toml`의 `rev`를 바꿉니다. 이 README의 커밋 번호도 고칩니다(두 브랜치 모두).
- **옛 커밋 남기기:** 다시 얹은 뒤에도 옛 커밋(`dafe478d` 등)이 지워지지 않게 태그나 브랜치를 남깁니다. 모눈의
  지난 버전들이 그 커밋으로 빌드되기 때문입니다.
- **W48을 뺄 때:** 다음 중 하나가 되면 W48을 빼고 storytold 포크로 돌아갑니다(둘 다 두지 않습니다).
  - 원본 winit 릴리스에 안드로이드 마우스 입력이 들어간 경우
  - storytold/winit PR #25(W35: 같은 일을 입력 장치 종류로 하는 수정, 아직 열려 있음)가 합쳐진 경우
- **커밋 단위:** 수정 하나에 커밋 하나를 둡니다. 원래 작성자 정보는 그대로 둡니다.

## 원본 winit

- 원본 저장소: [rust-windowing/winit](https://github.com/rust-windowing/winit)
- 문서: [docs.rs/winit](https://docs.rs/winit)
- 원본 README(영어): 기여 방법, 연락처, 최소 Rust 버전 정책
  ([master](https://github.com/rust-windowing/winit/blob/master/README.md),
  [v0.30.13](https://github.com/rust-windowing/winit/blob/v0.30.13/README.md))

## 라이선스

원본과 같이 Apache License 2.0입니다([LICENSE](LICENSE)). `dpi` 폴더에는 그 폴더의 라이선스 파일이 따로
있습니다.
