# 변경 기록

## 0.7.3 (2026-12-30)

- 소스 코드를 MIT 라이선스로 공개했습니다. 모든 배포 파일에 라이선스와 외부 라이브러리 고지를 넣었습니다. `renkov.exe`는 `--licenses`로 보여 줍니다.
- DBeaver에서 `https://anarchy54.github.io/renkov/` 주소로 설치하고 업데이트할 수 있습니다.
- 주석이 특이한 위치에 있으면 두 번 포맷할 때 줄바꿈이 달라지던 문제를 고쳤습니다.

## 0.7.2 (2026-12-30)

- `wrap` 주석을 `AND`, `OR` 조건에도 쓸 수 있습니다.
- `CASE`에서 `THEN` 하나를 다음 줄에 써야 하면 모든 `THEN`에서 줄을 바꿉니다(`breakAllThen`). `)`로 끝나는 조건 뒤에는 `) THEN 값`으로 이어 씁니다(`breakClosingThen`).
- 긴 계산식은 `+`, `-`, `||`마다 줄을 바꿉니다(`breakOperators`).
- `ON`의 조건을 다시 `ON` 아래 줄에 씁니다(`onStyle`의 기본값 `trailing`).
- `addParentheses` 옵션을 없앴습니다. 괄호를 넣지 않습니다.

## 0.7.1 (2026-12-29)

- 한 줄에 들어가지 않는 `CASE` 식은 `THEN` 앞에서 나누고 `WHEN`보다 한 단계 안쪽에 씁니다. `thenStyle`의 값은 `indented`(기본값), `aligned`, `trailing`입니다.

## 0.7.0 (2026-12-29)

- 줄을 나누는 방식을 네 가지 규칙으로 통일했습니다.
- `thenStyle`, `onStyle`, `breakReturn`, `breakMerge` 옵션을 추가했습니다.
- 긴 `ALTER TABLE`, `COMMENT ON`, `SET SESSION`도 줄 너비에 맞춰 나눕니다.
- 긴 컬럼 정의에서 `DECIMAL(38, 0)` 같은 타입이 쪼개지던 문제를 고쳤습니다.

## 0.6.1 (2026-12-29)

- `breakWhen`, `breakThen`, `breakParentheses` 옵션을 추가했습니다.
- `!=`를 `<>`로 씁니다(`standardOperators`).
- `-- renkov: list` 주석의 이름을 `-- renkov: wrap`으로 바꾸고, 함수 인자에도 쓸 수 있게 했습니다.

## 0.6.0 (2026-12-29)

- 데이터 타입을 정식 이름으로 씁니다(`fullTypeNames`).
- 줄바꿈 모양을 고르는 옵션 14개를 추가하고, 설정 화면을 종류별로 묶었습니다.
- 긴 `BETWEEN`, `JOIN` 조건, `FILTER`, `OVER`를 나누는 방식을 고쳤습니다.
- `GRANT`의 줄바꿈과 절 끝의 `/* */` 주석 위치를 고쳤습니다.

## 0.5.0 (2026-12-29)

- DBeaver 설정 화면에서 옵션을 바꿀 수 있습니다.
- CTE와 함수의 `RETURNS`, 구현부를 한 단계 들여 씁니다.
- 긴 함수 호출은 덜 나누는 방법부터 차례로 시도합니다.

## 0.4.0 (2026-12-29)

- 줄 너비를 넘는 목록을 한 줄에 하나씩 씁니다(`breakLists`).
- 문장 끝에 빠진 `;`를 넣습니다(`addSemicolon`).
- 포맷하지 않을 부분을 표시하는 `ignore`, `ignore-start`, `ignore-end` 주석과 목록 배치 주석을 추가했습니다.
- 기본 줄 너비를 100에서 80으로 바꿨습니다.

## 0.3.0 (2026-12-29)

- `breakSelect`, `breakFrom`, `breakWhere`, `breakCase`, `addAs` 옵션을 추가하고 모두 기본으로 켰습니다.
- 함수 이름을 기본으로 소문자로 씁니다.

## 0.2.0 (2026-12-29)

- exe 없이 쓸 수 있는 DBeaver 플러그인을 추가했습니다.
- macOS용 실행 파일은 더 이상 제공하지 않습니다.

## 0.1.0 (2026-12-27)

- 첫 버전입니다. VS Code 확장과 명령줄 프로그램을 제공합니다.
