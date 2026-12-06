# python — 참고 자료

이 폴더는 원본 KT 배포 자료 중 하드웨어 제어 방식을 확인하는 데 유용한 부분만 남긴 참고 자료입니다. 실행 대상이 아니며, 현재 장치에서 그대로 동작하지 않습니다.

- Python 2와 Raspbian Stretch(커널 4.9) 기준으로 작성되었습니다.
- 기가지니 클라우드 API(gRPC)가 종료되어 음성인식·음성합성·대화 호출은 사용할 수 없습니다.
- `ktkws`, `libkwscmdapi.so`는 32bit(armv7l) 전용이라 aarch64에서 로드할 수 없습니다.

| 파일                   | 참고할 점                                                                                                     |
| -------------------- | --------------------------------------------------------------------------------------------------------- |
| `gkit/_led.py`       | LED 애니메이션 9종 정의(OFF, ON, BLINK, BLINK\_3, BEACON, BEACON\_DARK, DECAY, PULSE\_SLOW, PULSE\_QUICK)와 PWM 구현 |
| `gkit/_button.py`    | 버튼 풀업, 하강 에지, 80ms 디바운스 구현                                                                                |
| `gkit/_drivers.py`   | 핀 정의. `GPIO_BUTTON = 29`(BOARD), `GPIO_LED = 31`(BOARD)                                                   |
| `gkit/_audio.py`     | 마이크 스트림과 16kHz 모노 상수, PCM 재생                                                                              |
| `gkit/_player.py`    | WAV 재생 보조                                                                                                 |
| `PCA9685/PCA9685.py` | I2C 서보 컨트롤러(PCA9685) 드라이버                                                                                 |

위 파일들은 `gkit` 패키지로 import 하도록 만들지 않았습니다. `__init__.py`, `grpc.py`, `kws.py`, `_config.py`는 종료된 서비스에 의존하거나 존재하지 않는 모듈을 import 하므로 제거했습니다. 개별 파일을 읽고 필요한 부분만 참고하세요.
