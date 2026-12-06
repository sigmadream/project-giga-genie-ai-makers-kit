# rasp4 — 로컬 받아쓰기 구현

목표는 이 장치에서 네트워크 없이 동작하는 한국어 받아쓰기를 만들고, 조립된 마이크와 스피커를 충분히 활용하는 것입니다. 코드는 Rust로 작성합니다.

## 문서

- [하드웨어와 연결 상태](./docs/hardware.md)
- [빌드와 배포](./docs/build.md)
- [받아쓰기 구현](./docs/dictation.md)
- [테스트 체크리스트](./docs/test-plan.md)
- [단독 배포](./docs/deploy.md)
- [문제 해결](./docs/troubleshooting.md)

### 앞으로의 계획

- [앞으로의 작업](./docs/roadmap.md): 현재 구조에서 개선할 항목과 우선순위
- [아케이드 버튼과 LED 활용](./docs/button.md): push-to-talk, 상태 표시, 소리 피드백
- [GUI 프로그램 방안](./docs/gui.md): Rust 데스크톱 앱으로 배포하는 방안
- [로컬 웹 계획](./docs/web.md): 브라우저에서 동작하기 위한 구조

## 빠른 시작

장치(`pi@192.168.50.196`)에서 프로젝트 폴더로 이동한 뒤 실행합니다.

```
cd ~/rasp4
./rust/target/debug/aimk status          # 하드웨어 상태 요약
./rust/target/debug/aimk dictate 5       # 5초 받아쓰기
./rust/target/debug/aimk listen 20       # 무음 감지까지 받아쓰기
./rust/target/debug/aimk echo 3          # 3초 녹음 후 스피커로 재생
```

받아쓰기는 모델 경로를 프로젝트 폴더 기준으로 찾으므로 `~/rasp4`에서 실행해야 합니다.

## 현재 상태

- 마이크 입력, 스피커 출력, 버튼, LED, 앰프 제어를 모두 Rust로 제어합니다.
- 받아쓰기는 Vosk 한국어 소형 모델로 로컬에서 동작합니다. 네트워크가 없어도 됩니다.
- KT 기가지니 클라우드 API는 서비스가 종료되어 사용하지 않습니다.
- 실제 장치에서 1~8번 테스트 항목을 모두 통과했습니다. 상세 결과와 알려진 문제는 [테스트 체크리스트](./docs/test-plan.md)에 있습니다.
- 남은 품질 문제는 받아쓰기 정확도입니다. 소형 모델의 한계로 보며, 개선 방향은 [앞으로의 작업](./docs/roadmap.md)에 정리했습니다.

## 기존 자료

`python/`은 원본 KT 배포 자료 중 일부만 남긴 참고 자료입니다. `nodejs/`, `driver/`, `lib/`, `data/`는 제거했고 초기 커밋에만 남아 있습니다. 판단 근거는 [하드웨어 문서](./docs/hardware.md)에 정리했습니다.

피드백 음원은 `rust/assets/`에 있습니다.
