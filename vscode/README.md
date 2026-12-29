# renkov: Trino SQL Formatter

Trino SQL 파일을 저장할 때 자동으로 포맷합니다. SELECT, DDL, DML, `WITH FUNCTION`, SQL 루틴, `MATCH_RECOGNIZE`, `JSON_TABLE`까지 Trino 문법을 지원합니다.

- 설치만 하면 `.sql` 파일에 바로 적용됩니다.
- 공백, 줄바꿈, 대소문자를 바꾸고 생략된 별칭의 `AS`와 문장 끝에 빠진 `;`를 넣고, `OR`와 섞인 `AND`에 괄호를 넣고, `INT`는 `INTEGER`로, `!=`는 `<>`로 바꿉니다. 모두 설정에서 끌 수 있습니다. SQL의 의미는 바꾸지 않습니다.
- 문법에 맞지 않는 문장은 그대로 두고 편집기에 위치를 표시합니다.
- `-- renkov: ignore` 주석 바로 아래의 문장, 컬럼, 조건 등은 포맷하지 않습니다. 구간은 `-- renkov: ignore-start`와 `-- renkov: ignore-end`로 표시합니다.
- `-- renkov: wrap fill`, `wrap 3`, `wrap keep` 주석을 목록이나 함수 인자의 첫 값 윗줄에 달아 줄 나누는 방식을 정할 수 있습니다.
- 선택한 부분만 포맷할 수도 있습니다(선택 영역 서식).

`renkov.`으로 시작하는 설정에서 줄 너비, 들여쓰기, 대소문자, 콤마 위치, 타입 이름, 그리고 `SELECT`부터 `CREATE TABLE`, 함수 정의까지 줄을 나누는 방식을 하나씩 바꿀 수 있습니다. 저장 시 포맷을 끄려면 `"[sql]": { "editor.formatOnSave": false }`를 설정합니다.
