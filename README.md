# GiGA Genie AI Makers Kit

> GiGA Genie AI Makers Kit은 공식 저장소가 삭제되고 관련 자료도 폐기되어 더 이상 원본 자료를 받을 수 없습니다. 이 저장소는 보존된 SDK 자료와 실제 조립된 장치 위에서 다시 작성한 구현을 담습니다.

GiGA Genie AI Makers Kit은 Raspberry Pi와 마이크/스피커 키트로 구성됩니다. 이 저장소에는 원본 SDK의 예제 코드가 보존되어 있습니다.

## 개발 방향

- `python/`, `nodejs/`의 기존 예제는 하드웨어 제어 방식과 API 사용법을 확인하기 위한 참고 자료로만 사용합니다.
- 실제 동작 코드는 이 장치에서 직접 검증하면서 새로 작성합니다.
- 원본 예제는 Python 2와 Raspbian Stretch(커널 4.9)를 전제로 하므로 현재 장치 환경에서는 그대로 실행되지 않습니다.

## 하드웨어 사양

### 본체

- 모델: Raspberry Pi 4 Model B Rev 1.4, RAM 8GB(리비전 `d03114`)
- SoC: Broadcom BCM2711, Cortex-A72 4코어, 최대 1.8GHz(`arm_boost=1` 활성)
- 메모리: 실제 사용 가능 7.6GiB, 스왑 2.0GiB(zram)
- 저장장치: microSD 16GB(`USDU1`), 루트 파티션 15GB 중 7.7GB 사용
- 전원/발열: 유휴 온도 62.8°C, 스로틀링 없음(`get_throttled=0x0`), 코어 전압 0.906V

### 운영체제

- Debian GNU/Linux 13 (trixie), 64bit(aarch64)
- 커널 6.18.65+rpt-rpi-v8
- 계정 `pi`, sudo 및 audio, video, gpio, i2c, spi 그룹 소속

### 네트워크

- wlan0 `192.168.50.196/24` (SSH 접속 주소)
- eth0 비활성

### 소프트웨어 현황

- Python 3.13.5, pip 25.1.1
- 설치됨: numpy 2.2.4, gpiozero, lgpio, smbus, smbus2, RPi.GPIO 0.7.2, i2c-tools, ffmpeg 7.1.5, chromium 156
- 미설치: PyAudio 본체(`types-pyaudio` 스텁만 존재), grpcio, Node.js/npm, mplayer

## 장치 연결

KT에서 판매한 마이크/스피커 키트를 부스트 킷과 함께 라즈베리파이에 조립한 상태입니다.

### 확인된 연결 상태

- 스피커 앰프(AD82011): I2C 버스 1에서 응답 확인
- 마이크(CX20921): GPIO 제어선과 I2S 데이터선으로 연결되나, I2S가 커널에서 활성화되지 않아 오디오 입력 장치가 생성되지 않음
- LED: GPIO 출력으로 동작 가능
- 버튼: GPIO 입력으로 연결됨

### I2C

사용 버스는 1번(`/dev/i2c-1`, GPIO2/GPIO3)이며 커널 설정에 `dtparam=i2c_arm=on`이 적용되어 있습니다. 스캔 결과 응답한 장치는 0x34 하나입니다.

| 항목 | 값 |
| --- | --- |
| 버스 | i2c-1 |
| 주소 | 0x34 |
| 장치 | AD82011 스피커 앰프 |

`i2c-20`, `i2c-21`은 brcmstb HDMI DDC 버스로, 스캔 시 다수의 주소가 보이는 것은 정상이며 실제 센서가 아닙니다.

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

원본 코드는 모두 `GPIO.setmode(GPIO.BOARD)` 기준이므로 BOARD 29, 31을 그대로 쓰면 BCM 5, 6으로 매핑됩니다. 새로 작성하는 코드에서는 BCM 번호를 명시하는 편이 혼동이 없습니다.

### 오디오 장치

현재 ALSA에는 재생 장치만 존재하고 캡처 장치가 없습니다.

- card 0: vc4hdmi0 (HDMI 재생)
- card 1: vc4hdmi1 (HDMI 재생)
- card 2: bcm2835 Headphones (3.5mm 재생)
- 캡처 장치(`arecord -l`): 없음

즉 마이크로 들어오는 음성을 받으려면 I2S 사운드 카드를 커널에 올려야 하고, 스피커로 내보내는 경로는 앰프 초기화 후 사용할 수 있습니다.

### 커널 부팅 설정

`/boot/firmware/config.txt`의 현재 관련 항목은 아래와 같습니다.

- `dtparam=i2c_arm=on` (활성)
- `#dtparam=i2s=on` (주석 상태, 활성 필요)
- `#dtparam=spi=on` (주석 상태)
- `dtparam=audio=on` (bcm2835 아날로그/HDMI 오디오 로드)
- `dtoverlay=vc4-kms-v3d`
- `arm_64bit=1`, `arm_boost=1`

## 주의 사항

### 원본 드라이버 패키지는 이 장치에 적용할 수 없습니다

`driver/AIMakersKit-DriverPackage.tgz`는 Raspbian Stretch, 커널 4.9.41-v7+ 32bit를 전제로 만들어졌습니다. 현재 장치는 커널 6.18 aarch64이므로 아래와 같은 문제가 있습니다.

- `aimk-install.sh`가 `/lib/modules/4.9.41-v7+/...` 경로에 커널 모듈을 복사하므로 현재 커널에는 적용되지 않습니다.
- `KT-GenieKit-I2S.ko`, `snd-soc-*.ko`는 32bit ARM relocatable 모듈이라 aarch64 커널에 로드할 수 없습니다.
- init 스크립트가 `python`(Python 2)을 호출하지만 현재 장치에는 Python 2가 없습니다.
- 스크립트가 `dtparam=audio=on`을 주석 처리하고 `snd_bcm2835`를 블랙리스트에 추가하므로, 실행하면 기존 오디오 장치 구성이 바뀝니다.

따라서 이 패키지의 설치 스크립트는 실행하지 않고, 레지스터 값과 GPIO 제어 순서만 참고합니다.

### 32bit 전용 바이너리

`lib/libkwscmdapi.so`와 `python/install/ktkws-*.egg`는 armv7l(32bit)용입니다. 64bit 사용자 공간에서는 로드할 수 없으므로 호출어 감지 기능은 별도 대응이 필요합니다.

### 자격 증명

`python/gkit.config`와 여러 예제 파일에 기가지니 클라이언트 키가 평문으로 들어 있고, `python/you-shall-not-pass-c59f3-firebase-adminsdk-*.json`은 Firebase 서비스 계정 키로 보입니다. 사용 전에 폐기하고 새 키로 교체하는 것을 권장합니다.

## 검증 명령

장치에서 아래 명령으로 상태를 확인했습니다.

```
cat /proc/device-tree/model
uname -a
cat /etc/os-release
free -h ; df -h /
vcgencmd measure_temp ; vcgencmd get_throttled
i2cdetect -y 1
i2cget -y 1 0x34 0x25
pinctrl get 0-27
cat /proc/asound/cards ; arecord -l ; aplay -l
grep -vE '^#|^$' /boot/firmware/config.txt
```

## Directory

```
data/       : KWS model data, Sound data, etc.
driver/     : AI Makers Kit Drivers Package(audio/mic)
lib/        : GiGA Genie KWS shared library for Raspberry Pi
nodejs/     : Node.js support
python/     : Python support
ref/        : 키트 구성품 사진
LICENSE     : MIT License
README.md   : this file
```

## License

[MIT license.](https://github.com/gigagenie/ai-makers-kit/blob/master/LICENSE)
