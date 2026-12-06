# 문제 해결

## 마이크에서 소리가 전혀 안 들어옴

증상: `level`이나 `record`에서 rms가 0, ffmpeg 기준 -91dB.

원인: GPIO26(마이크 제어)이 low이거나 입력 상태입니다.

```
pinctrl get 26
pinctrl set 26 op dh
```

Rust 명령은 녹음 시작 시 자동으로 올리므로, 이 경우 캡처 장치 번호가 잘못되었는지도 함께 확인합니다.

```
arecord -l
```

## card 3이 없음

원인: I2S 오버레이가 적용되지 않았습니다.

```
grep -nE "^(dtparam=i2s|dtoverlay=googlevoicehat)" /boot/firmware/config.txt
```

두 줄이 없으면 추가하고 재부팅합니다. 적용 전 설정 백업은 `config.txt.bak`에 있습니다.

## `default` 장치를 열 수 없음 (errno 524)

원인: 이 구성에는 기본 장치 별칭이 없습니다.

해결: 항상 `plughw:3`으로 지정합니다. 캡처와 재생이 같은 voiceHAT I2S 카드입니다.

## 스피커가 조용함

원인: AD82011 레지스터가 초기화되지 않았습니다. 마스터 볼륨이 0xff(최소)입니다.

```
./rust/target/debug/aimk amp-init
```

재생 장치가 `plughw:3`(voiceHAT I2S)인지 확인합니다. 3.5mm 잭(card 2)으로 재생하면 명령은 성공하지만 실제로는 소리가 나지 않습니다.

```
speaker-test -D plughw:3 -c 2 -t sine -f 440 -l 1
```

## 캡처에서 Broken pipe(32) 오류

증상: 앞선 녹음이나 재생 직후 `listen`·`dictate`를 실행하면 `snd_pcm_readi`가 EPIPE로 실패.

원인: ALSA 캡처 버퍼 overrun입니다. 현재 구현은 overrun을 만나면 PCM을 다시 prepare하고 계속 읽으므로 같은 오류가 나면 로그를 알려주세요.

## 재생이 끝나지 않고 멈춤

원인: 이전 구현에서 마지막 샘플을 무한히 다시 쓰는 문제가 있었습니다. 현재 코드는 남은 프레임을 계산해 처리하고, EAGAIN이면 잠시 대기합니다. 같은 증상이 보이면 재생 길이를 확인해 알려주세요.

## 빌드에서 `cannot find -lvosk`

원인: 공유 라이브러리가 링크 경로에 없습니다.

저장소 `lib/libvosk.so`가 있는지 확인합니다. 빌드 스크립트가 그 경로를 링크하고 `$ORIGIN` RUNPATH를 박으므로 `/usr/local/lib` 설치는 필요하지 않습니다.

```
ls lib/libvosk.so
ldd rust/target/release/aimk | grep vosk
```

## 로컬(macOS)에서 빌드 실패

원인: `gpiocdev`는 리눅스 GPIO uAPI 전용입니다.

해결: 장치에서 빌드합니다. 로컬은 소스 편집과 동기화 용도로만 사용합니다.

## 릴리스 빌드가 너무 오래 걸림

원인: Pi4 CPU에서 Vosk FFI와 의존성 최적화에 시간이 걸립니다.

해결: 백그라운드로 돌리고 로그를 확인합니다.

```
nohup cargo build --release > /tmp/build.log 2>&1 &
tail -f /tmp/build.log
```

## 인식 결과가 부정확함

- 모델을 더 큰 것으로 바꿉니다(정확도는 오르지만 Pi4에서 느려질 수 있음).
- 조용한 환경에서 마이크와 30cm 이내 거리로 말합니다.
- `listen`의 무음 기준(-45dB)과 대기 시간(1.2초)을 조정합니다.
- 더 높은 정확도가 필요하면 `stt.rs`만 whisper-rs로 교체합니다.

## 클라우드 API 예제가 실패함

원인: KT 기가지니 서비스가 종료되었습니다. `gate.gigagenie.ai:4080`이 닫혀 있습니다. `python/`에 남은 참고 코드와 삭제된 `nodejs/` 예제처럼 gRPC를 쓰는 코드는 사용하지 않습니다.
