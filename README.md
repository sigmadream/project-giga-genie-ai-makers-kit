# GiGA Genie AI Makers Kit for 2026

> GiGA Genie AI Makers Kit은 공식 저장소가 삭제되고 관련 자료도 폐기되어 더 이상 원본 자료를 받을 수 없습니다. 이 저장소는 보존된 SDK 자료와 실제 조립된 장치 위에서 다시 작성한 구현을 담습니다. GiGA Genie AI Makers Kit은 Raspberry Pi와 마이크/스피커 키트로 구성됩니다. 소프트웨어가 제대로 작동하지 않기 떄문에, 해당 소프트웨어를 작동시킬 수 있도록 수정하였습니다. 하드웨어는 기존의 것을 그대로 활용하도록 하겠습니다.

## 하드웨어 사양

마이크/스피커 키트를 부스트 킷과 함께 라즈베리파이에 조립한 상태입니다.

### 본체

- 모델: Raspberry Pi 4 Model B Rev 1.4, RAM 8GB(리비전 `d03114`)
- SoC: Broadcom BCM2711, Cortex-A72 4코어, 최대 1.8GHz(`arm_boost=1` 활성)
- 메모리: 실제 사용 가능 7.6GiB, 스왑 2.0GiB(zram)
- 저장장치: microSD 16GB(`USDU1`), 루트 파티션 15GB 중 7.7GB 사용
- 전원/발열: 유휴 온도 62.8°C, 스로틀링 없음(`get_throttled=0x0`), 코어 전압 0.906V

### 운영체제

- Debian GNU/Linux 13 (trixie), 64bit(aarch64)
- 커널 6.18.65+rpt-rpi-v8
- 계정 `pi` (root 권한)

### 네트워크

- wlan0 `192.168.50.196/24` (SSH 접속 주소)
- eth0 비활성

### 소프트웨어 현황

- Python 3.13.5, pip 25.1.1
- 설치됨: numpy 2.2.4, gpiozero, lgpio, smbus, smbus2, RPi.GPIO 0.7.2, i2c-tools, ffmpeg 7.1.5, chromium 156, Flask 3.1.1
- 미설치: PyAudio 본체(`types-pyaudio` 스텁만 존재), grpcio, Node.js/npm, mplayer, espeak 등 TTS

### I2C

사용 버스는 1번(`/dev/i2c-1`, GPIO2/GPIO3)이며 커널 설정에 `dtparam=i2c_arm=on`이 적용되어 있습니다. 스캔 결과 응답한 장치는 0x34 하나입니다.

| 항목 | 값 |
| --- | --- |
| 버스 | i2c-1 |
| 주소 | 0x34 |
| 장치 | AD82011 스피커 앰프 |

앰프 레지스터를 읽은 결과는 아래와 같습니다. 원본 초기화 스크립트(`SPK-AD82011-Init.py`)가 기록하는 값과 다르므로, 초기화가 적용되지 않은 상태로 판단됩니다.

| 레지스터 | 의미 | 현재값 | 초기화 기대값 |
| --- | --- | --- | --- |
| 0x00 | State_Control_1 | 0x01 | 0x00 |
| 0x01 | State_Control_2 | 0x81 | 0x81 |
| 0x02 | State_Control_3 | 0x10 | 0x50 |
| 0x03 | Master_Volume | 0xff | 0x4e |
| 0x04 | Channel_1_Volume | 0x18 | 0x18 |
| 0x05 | Channel_2_Volume | 0x18 | 0x18 |
| 0x06 | Under_Voltage_Selection | 0xa2 | 0xa2 |
| 0x07 | State_Control_4 | 0x36 | 0xfe |
| 0x08 | DRC_Limiter | 0x6a | 0x6a |
| 0x25 | Device_Number | 0x34 | 0x34 |
| 0x2e | Reserved | 0x00 | 0x30 |
| 0x2f | Reserved | 0x00 | 0x06 |

0x03이 0xff인 것은 마스터 볼륨이 최소(음소거)로 내려간 상태이며, 앰프를 초기화해야 소리가 출력됩니다.

### GPIO

물리 핀(BOARD) 번호와 BCM 번호를 함께 기록합니다. 조회는 `pinctrl get 0-27`로 수행했습니다.

| 용도 | BOARD | BCM | 방향 | 현재값 | 비고 |
| --- | --- | --- | --- | --- | --- |
| 스피커 앰프 | - | GPIO2, GPIO3 | I2C | - | SDA1/SCL1 |
| 마이크 CX20921 제어 | 37 | GPIO26 | 출력(HIGH) | high | 초기화 시 HIGH로 올림 |
| 버튼 | 29 | GPIO5 | 입력(pull-up) | high | 누르면 low, 원본 코드는 `GPIO_BUTTON=29` |
| LED | 31 | GPIO6 | 출력 | low | PWM 제어, 원본 코드는 `GPIO_LED=31` |
| I2S (마이크 입력) | - | GPIO18, GPIO19, GPIO20, GPIO21 | 미설정 | input | I2S 비활성 상태 |

원본 코드는 모두 `GPIO.setmode(GPIO.BOARD)` 기준이므로 BOARD 29, 31을 그대로 쓰면 BCM 5, 6으로 매핑됩니다. 새로 작성하는 코드에서는 BCM 번호를 명시하도록 하겠습니다.

### 오디오 장치

현재 ALSA에는 재생 장치와 캡처 장치가 함께 있습니다.

- card 0: vc4hdmi0 (HDMI 재생)
- card 1: vc4hdmi1 (HDMI 재생)
- card 2: bcm2835 Headphones (3.5mm 재생, 사용하지 않음)
- card 3: snd_rpi_googlevoicehat_soundcard (voiceHAT I2S, 캡처와 재생 모두 사용)

물리 키트의 마이크와 스피커는 모두 card 3(voiceHAT I2S)에 연결됩니다. 캡처는 `plughw:3`, 재생도 `plughw:3`으로 지정합니다. 3.5mm 잭(card 2)으로 재생하면 명령은 성공하지만 실제로는 소리가 나지 않습니다.

캡처와 재생의 동시 사용(풀 듀플렉스)은 되지만, 마이크는 한 프로세스만 점유할 수 있습니다. 동시 캡처를 시도하면 `Device or resource busy`로 실패합니다.

### 커널 부팅 설정

`/boot/firmware/config.txt`의 현재 관련 항목은 아래와 같습니다.

- `dtparam=i2c_arm=on` (활성)
- `#dtparam=i2s=on` (주석 상태, 활성 필요)
- `#dtparam=spi=on` (주석 상태)
- `dtparam=audio=on` (bcm2835 아날로그/HDMI 오디오 로드)
- `dtoverlay=vc4-kms-v3d`
- `arm_64bit=1`, `arm_boost=1`

## 주의 사항

### 원본 배포 자료는 정리했습니다

초기 커밋에는 KT 원본 배포 자료 전체가 들어 있었습니다. 현재 장치(커널 6.18 aarch64)에서는 아래 항목을 쓸 수 없거나 목표와 무관해 저장소에서 제거했습니다.

| 제거한 항목 | 이유 |
| --- | --- |
| `nodejs/` | 커밋된 `node_modules` 58MB, 32bit 네이티브 모듈, 종료된 gRPC 예제 |
| `driver/` | 커널 4.9.41-v7+ 32bit 전용 모듈과 설치 스크립트. 실행하면 현재 오디오 구성을 깨뜨림 |
| `lib/` | armv7l(32bit) 호출어 감지 라이브러리 |
| `data/kwsmodel.pack` | 호출어 감지 전용 모델. 클라우드 종료로 사용 불가 |
| `data/gigagenieRPC.proto`, `ca-bundle.pem` | 종료된 gRPC 클라우드 전용 |

제거한 자료에서 실제로 필요했던 정보는 이미 옮겨 두었습니다.

- AD82011 레지스터 초기값: `rust/src/amp.rs`의 `INIT_SEQUENCE`
- 마이크 제어 핀(BOARD 37 = GPIO26): `rust/docs/hardware.md`
- 피드백 음원 `sample_sound.wav`, `sample_yes.wav`: `rust/assets`

원본이 필요하면 초기 커밋에서 꺼낼 수 있습니다. 단 Firebase 서비스 계정 키 파일은 유출 방지를 위해 공개 이력에서 완전히 삭제했으므로 꺼낼 수 없습니다.

```
git show 4b9ff30 --stat
git show 4b9ff30:driver/AIMakersKit-DriverPackage.tgz > AIMakersKit-DriverPackage.tgz
```

### 32bit 전용 바이너리

원본의 호출어 감지 라이브러리와 ktkws 확장 모듈은 armv7l(32bit)용이었습니다. 64bit 사용자 공간에서는 로드할 수 없어 현재는 버튼(BCM5)으로 대화를 시작합니다.

### 자격 증명

원본 예제에는 기가지니 클라이언트 키가 평문으로 들어 있었고 Firebase 서비스 계정 키도 포함되어 있었습니다. 두 종류 모두 삭제했으니, 이미 노출된 키라면 발급처에서 폐기해야 합니다. 전체 이력은 초기 커밋에 남아 있습니다.

## 검증 명령

장치에서 아래 명령으로 상태를 확인했습니다. 실제 실행 결과와 알려진 문제는 [테스트 체크리스트](./rust/docs/test-plan.md)에 정리했습니다.

```
cat /proc/device-tree/model
uname -a
cat /etc/os-release
free -h ; df -h /
vcgencmd measure_temp ; vcgencmd get_throttled
/usr/sbin/i2cdetect -y 1
/usr/sbin/i2cget -y 1 0x34 0x25
pinctrl get 5 ; pinctrl get 6 ; pinctrl get 26
cat /proc/asound/cards ; arecord -l ; aplay -l
grep -vE '^#|^$' /boot/firmware/config.txt
speaker-test -D plughw:3 -c 2 -t sine -f 440 -l 1
```

## 앞으로의 계획

- [앞으로의 작업](./rust/docs/roadmap.md): 현재 구조에서 개선할 항목과 우선순위
- [아케이드 버튼과 LED 활용](./rust/docs/button.md): push-to-talk, 상태 표시, 소리 피드백
- [GUI 프로그램 방안](./rust/docs/gui.md): Rust 데스크톱 앱으로 배포하는 방안
- [로컬 웹 계획](./rust/docs/web.md): 브라우저에서 동작하기 위한 구조

## Directory

```
rust/       : 로컬 받아쓰기 구현, 문서, 피드백 음원
python/     : 원본 참고 자료(LED/버튼/I2C 드라이버 몇 개만 보존)
ref/        : 키트 구성품 사진
scripts/    : 단독 배포 패키지 생성
lib/        : libvosk.so(aarch64)
AGENTS.md   : 프로젝트 목표와 작업 기준
LICENSE     : MIT License
README.md   : 이 문서
```

## License

MIT
