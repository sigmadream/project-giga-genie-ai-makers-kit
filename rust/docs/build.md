# 빌드와 배포

## 필요한 패키지

장치에 이미 설치된 항목과 새로 설치한 항목입니다.

| 패키지 | 용도 | 상태 |
| --- | --- | --- |
| rustc, cargo | 빌드 | 설치됨 (1.100.1) |
| libasound2-dev | ALSA 캡처·재생 | 새로 설치 |
| pkg-config | ALSA 크레이트 빌드 | 새로 설치 |
| libvosk.so | 받아쓰기 엔진 | 새로 설치 |

## 받아쓰기 엔진과 모델

- 엔진: Vosk (오프라인, 스트리밍)
- 라이브러리: `libvosk.so` (aarch64) → 저장소 `lib/`에 두고 빌드 시 `build.rs`가 링크합니다. 시스템 설치가 필요 없습니다.
- 모델: `models/vosk-model-small-ko-0.22` (압축 83MB, 해제 253MB). 저장소에는 넣지 않고 릴리스 자산으로 배포합니다.

모델을 다시 받아야 할 때:

```
mkdir -p models && cd models
curl -LO https://alphacephei.com/vosk/models/vosk-model-small-ko-0.22.zip
unzip vosk-model-small-ko-0.22.zip
```

## 빌드

로컬(macOS)에서는 GPIO 커널 인터페이스 크레이트가 컴파일되지 않으므로 장치에서 빌드합니다. 소스는 rsync로 동기화합니다.

```
rsync -az --exclude target ~/Works/rasp4/rust/ pi@192.168.50.196:~/rasp4/rust/
ssh pi@192.168.50.196 'cd ~/rasp4/rust && cargo build'
```

릴리스 빌드는 장치에서 10분 이상 걸립니다. 백그라운드로 돌리는 편이 좋습니다.

```
ssh pi@192.168.50.196 'cd ~/rasp4/rust && nohup cargo build --release > /tmp/build.log 2>&1 &'
```

## 의존성

| 크레이트 | 역할 |
| --- | --- |
| gpiocdev | 리눅스 GPIO uAPI 직접 사용 (버튼, LED, 마이크 제어) |
| alsa | PCM 캡처와 재생 |
| vosk | 오프라인 음성인식 |

I2C는 표준 파일 입출력과 `ioctl`로 직접 제어하므로 추가 크레이트가 없습니다.

## 실행 위치

모델은 실행 파일 위치를 기준으로 자동 탐색합니다(`bin/../models`, `bin/../../models`, `bin/../../../models`, 현재 디렉터리의 `models` 순서). 어디서 실행해도 되고, 다른 모델을 쓰려면 두 번째 인자로 경로를 넘깁니다.

```
./rust/target/debug/aimk dictate 5 /절대/경로/모델
```

## 권한

사용자 `pi`가 `gpio`, `i2c`, `audio` 그룹에 속해 있어 별도 권한 상승 없이 동작합니다. `sudo`가 필요한 작업은 커널 설정 변경과 `libvosk.so` 배치뿐입니다.
