# 테스트 체크리스트

장치에서 직접 확인해야 하는 항목입니다. 각 항목은 명령과 기대 결과를 함께 적었습니다. 모든 명령은 장치의 `~/rasp4`에서 실행합니다.

## 1. 준비 확인

```
cd ~/rasp4
./rust/target/debug/aimk status
```

- 기대: 모델, GPIO, I2C, 오디오 장치 정보가 출력됩니다.

```
cat /proc/asound/cards
```

- 기대: card 3(voicehat)이 있어야 합니다. card 3이 없으면 재부팅 후 `dtparam=i2s=on`과 `dtoverlay=googlevoicehat-soundcard` 적용 여부를 확인합니다. 캡처와 재생 모두 card 3을 씁니다.

```
/sbin/ldconfig -p | grep vosk
ls ~/rasp4/models/vosk-model-small-ko-0.22
```

- 기대: `libvosk.so`가 잡히고 모델 폴더가 있어야 합니다.

## 2. 앰프 초기화

```
./rust/target/debug/aimk amp
./rust/target/debug/aimk amp-init
./rust/target/debug/aimk amp
```

- 기대: 첫 덤프에서 0x03이 0xff(무음), 초기화 후 0x4e로 바뀝니다. 0x25가 0x34로 유지되어야 합니다.

## 3. 마이크 입력

```
./rust/target/debug/aimk level 10
```

- 말을 하지 않을 때: rms가 낮고 막대가 거의 없습니다.
- 말을 할 때: 막대가 늘어납니다.
- 기대: 조용한 환경에서 -60dB 근처, 말할 때 -30dB 이내로 올라갑니다.

문제가 있으면 GPIO26이 high인지 확인합니다.

```
pinctrl get 26
```

## 4. 스피커 출력

```
./rust/target/debug/aimk echo 3
```

- 3초 녹음 후 자동으로 재생됩니다.
- 기대: 방금 한 말이 스피커로 들립니다. 소리가 없으면 2번(앰프 초기화)을 다시 확인합니다.

## 5. 받아쓰기

```
./rust/target/debug/aimk dictate 5
```

- 기대: 말하는 동안 부분 결과가 갱신되고, 5초 뒤 최종 문장이 출력됩니다.

```
./rust/target/debug/aimk listen 20
```

- 기대: 말이 끝나고 1.2초 뒤에 자동으로 결과가 나옵니다.
- 조용한 방에서 또박또박 말할 때 인식률이 가장 좋습니다.

확인할 문장 예시:

- "오늘 날씨가 좋습니다"
- "로컬에서 동작하는 받아쓰기를 만듭니다"
- "마이크와 스피커를 확인합니다"

## 6. 버튼

```
./rust/target/debug/aimk button-poll 30
```

- 30초 동안 버튼을 여러 번 누릅니다.
- 기대: 누를 때마다 `pressed`, 뗄 때 `released`가 출력됩니다.

간헐적으로 잡히지 않으면 5ms 폴링 창을 벗어난 짧은 입력일 수 있습니다. 에지 방식은 다음 명령으로 확인합니다.

```
./rust/target/debug/aimk button-watch
```

## 7. LED

```
./rust/target/debug/aimk led 5
```

- 기대: 5회 점멸합니다.

## 8. 재부팅 후 재확인

```
sudo reboot
```

재부팅 후 3번(마이크), 5번(받아쓰기)이 그대로 동작해야 합니다. 오디오 카드와 I2S 설정은 부팅 시 자동 적용됩니다. 앰프는 초기화가 필요하므로 2번을 다시 실행합니다.

## 9. 성능 관찰

```
time ./rust/target/debug/aimk dictate 10
```

- 기대: 10초 발화에 대해 지연이 크지 않아야 합니다. 릴리스 빌드가 더 빠릅니다.

```
./rust/target/release/aimk dictate 10
```

## 결과 기록

2026-12-06 실제 장치(Raspberry Pi 4, 커널 6.18.65, aarch64)에서 실행한 결과입니다.

| 항목 | 통과 | 비고 |
| --- | --- | --- |
| 앰프 초기화 | 통과 | 부팅 직후에도 볼륨 0x4e 유지. `amp-init` 재실행 정상 |
| 마이크 레벨 | 통과 | 조용 -76~-56dB, 발화 -39~-22dB. GPIO26 high 확인 |
| 스피커 재생 | 통과 | 재생 장치를 `plughw:2`에서 `plughw:3`으로 정정한 뒤 소리 확인 |
| 고정 시간 받아쓰기 | 통과 | 부분 결과 갱신과 최종 문장 출력 동작. 인식률은 낮음 |
| 무음 감지 받아쓰기 | 통과 | 말이 끝나고 1.2초 뒤 자동 종료 |
| 버튼 | 통과 | `button-watch` 에지 5회 1:1 검출. `button-poll`은 5ms 폴링에서 바운스로 진동 |
| LED | 통과 | 5회 점멸 |
| 재부팅 후 동작 | 통과 | card 3과 I2S 자동 복구, 마이크 rms -24dBFS, 스피커 재생 정상 |

### 알려진 문제

- 받아쓰기 인식률이 낮습니다. 예: "오늘 날씨가 좋습니다" → "김미자씨 나아져 줍니다 네 나라 빛나". 입력 레벨은 충분하므로 소형 모델(vosk-model-small-ko-0.22)의 한계로 판단됩니다.
- 표준출력을 마지막에 한꺼번에 기록하므로 `speak now` 안내와 실시간 부분 결과가 녹음 중에는 보이지 않습니다. 말 시작 시점을 잡기 어렵습니다.
- `button-poll`은 5ms 간격으로 값을 읽어 접점 바운스를 그대로 출력합니다. 실제 누름 판정에는 `button-watch`(80ms 디바운스)를 사용합니다.
