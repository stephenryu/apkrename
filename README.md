# apkrename

APK 파일의 versionName을 읽어 `{label}_{version}.apk` 형식으로 복사합니다.

## 빌드

```bash
cargo build --release
```

## 사용법

```
apkrename [OPTIONS] <SRC>
```

### 인자

| 인자 | 설명 |
|------|------|
| `<SRC>` | 원본 APK 파일 경로 |

### 옵션

| 옵션 | 설명 | 기본값 |
|------|------|--------|
| `-l, --label <LABEL>` | 출력 파일명 앞에 붙을 레이블 | 원본 파일명 |
| `-o, --output <DIR>` | 출력 디렉토리 | 현재 디렉토리 |
| `--apk-version <VERSION>` | 버전 문자열 (지정 시 APK 파싱 생략) | APK에서 자동 추출 |
| `--aapt <PATH>` | aapt 실행 파일 또는 build-tools 디렉토리 경로 | PATH에서 자동 탐색 |
| `-V, --version` | 버전 정보 출력 | |
| `-h, --help` | 도움말 출력 | |

### 예시

```bash
# label 생략 — 원본 파일명(app-release)이 label로 사용됨
apkrename app-release.apk
# → app-release_1.2.3.apk

# label 지정
apkrename app-release.apk --label appname
# → appname_1.2.3.apk

# 출력 디렉토리 지정
apkrename app-release.apk --label appname --output D:\release

# Android SDK build-tools 디렉토리 지정
apkrename app-release.apk --label appname --aapt "D:\Android\Sdk\build-tools\36.1.0"

# 버전 직접 지정 (aapt 불필요)
apkrename app-release.apk --label appname --apk-version 2.1.0
```

## 동작

1. `<SRC>` APK 존재 여부 확인
2. `--label` 미지정 시 원본 파일명(확장자 제외)을 레이블로 사용
3. `--apk-version` 미지정 시 `aapt d badging`으로 `versionName` 추출 (추출 실패 시 `0.0.0`)
4. `{label}_{version}.apk`로 복사

### aapt 탐색 순서

1. `--aapt <PATH>` 지정 시 해당 경로 사용 (디렉토리이면 `aapt.exe` / `aapt` 자동 추가)
2. 미지정 시 PATH에서 `aapt` 자동 탐색
