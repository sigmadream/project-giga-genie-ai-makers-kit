# 단독 배포

이 문서는 시스템에 아무것도 설치하지 않고 폴더 하나로 배포하는 방법을 설명합니다. `libvosk.so`와 모델을 프로젝트 안에 두고, 실행 파일이 `$ORIGIN` 기반 RUNPATH로 라이브러리를 찾습니다.

## 배포 폴더 구조

`scripts/package.sh`가 만드는 구조입니다.

```
aimk/                        (배포 루트)
  aimk                       실행 스크립트(bin/aimk 호출)
  bin/aimk                   실제 바이너리
  lib/libvosk.so             받아쓰기 엔진
  models/                    Vosk 모델을 여기에 풀어 놓음
  assets/*.wav               피드백 음원
  README.md
```

`aimk` 실행 스크립트는 폴더 위치를 스스로 찾으므로 어디로 옮겨도 됩니다.

```
./aimk status
./aimk listen 20
```

## 라이브러리 찾기

바이너리에는 다음 RUNPATH가 박혀 있습니다.

```
$ORIGIN/../../../lib:$ORIGIN/../lib:$ORIGIN/../../lib
```

- `bin/aimk`로 배포하면 `$ORIGIN/../lib`가 `<배포 루트>/lib`이 되어 `libvosk.so`를 찾습니다.
- 개발 빌드(`rust/target/release/aimk`)에서는 `$ORIGIN/../../../lib`가 `<프로젝트>/lib`입니다.
- 시스템 경로(`/usr/local/lib`)에 사본이 있어도 동작하지만, 없어도 이 폴더만으로 실행됩니다.

`ldd bin/aimk`로 실제 사용 경로를 확인할 수 있습니다.

```
libvosk.so => /path/to/deploy/bin/../lib/libvosk.so
```

## 모델 배포

모델은 용량(압축 83MB, 해제 253MB) 때문에 GitHub 저장소에 넣지 않고 릴리스 자산으로만 배포합니다. 사용자는 받아서 직접 풉니다.

```
cd models
curl -LO https://alphacephei.com/vosk/models/vosk-model-small-ko-0.22.zip
unzip vosk-model-small-ko-0.22.zip
```

결과 경로는 `models/vosk-model-small-ko-0.22`여야 합니다. 다른 위치에 두려면 모델 경로를 인자로 넘깁니다.

```
./aimk dictate 5 /경로/vosk-model-small-ko-0.22
```

## 패키지 만들기

장치에서 릴리스 빌드 후 스크립트를 실행합니다.

```
cd ~/rasp4/rust && cargo build --release
~/rasp4/scripts/package.sh ~/aimk-dist
```

`libvosk.so`는 저장소의 `lib/libvosk.so`를 사용합니다. 이 파일이 없으면 `build.rs`가 빌드를 중단합니다.

## 주의

- `libvosk.so`는 aarch64용입니다. 다른 아키텍처에서는 해당 아키텍처용 파일로 교체해야 합니다.
- 모델 폴더 이름은 `stt.rs`의 `MODEL_DIR` 상수와 같아야 자동 탐색이 됩니다.
