# Renkov: Trino SQL Formatter

Formats [Trino](https://trino.io) SQL when you save: queries, DDL, DML, `WITH FUNCTION`, SQL routines, `MATCH_RECOGNIZE`, `JSON_TABLE` and dbt templates. ([한국어](#한국어))

```sql
-- before
select o.id, sum(case when status = 'paid' then amount else 0 end) paid from orders o join users u on o.user_id=u.id where dt >= date '2026-01-01' and u.country in ('KR','JP') group by 1;

-- after
SELECT
    o.id,
    sum(
        CASE
            WHEN status = 'paid' THEN amount
            ELSE 0
        END
    ) AS paid
FROM
    orders AS o
    JOIN users AS u ON o.user_id = u.id
WHERE
    dt >= DATE '2026-01-01'
    AND u.country IN ('KR', 'JP')
GROUP BY 1;
```

- Works right after installation for `.sql` and `.trino` files. To turn off formatting on save, set `"[sql]": { "editor.formatOnSave": false }`.
- Queries keep their meaning. Renkov changes white space and letter case, adds a missing `AS` and `;`, and writes `INTEGER` for `INT` and `<>` for `!=`. Statements with a syntax error stay as they are, are marked in the editor and get a comment like `-- [renkov error] 3:15 unexpected ')'` above them, which goes away once the error is fixed.
- Settings cover line width, indentation, case, commas, and where each clause breaks. Search for `renkov` in the settings.
- To keep a part as it is, write `-- renkov: ignore` above a statement, column or condition, or put it between `-- renkov: ignore-start` and `-- renkov: ignore-end`.
- To choose the layout of a list, write `-- renkov: wrap 3`, `wrap fill` or `wrap keep` above its first value.
- It runs as a WebAssembly module inside the extension, needs no other program and sends nothing anywhere.

[GitHub](https://github.com/anarchy54/renkov#readme) has the full list of settings and rules (in Korean) and a plugin for DBeaver. Renkov is not an official Trino project.

## 한국어

Trino SQL 파일을 저장할 때 자동으로 포맷합니다. SELECT, DDL, DML, `WITH FUNCTION`, SQL 루틴, `MATCH_RECOGNIZE`, `JSON_TABLE`까지 Trino 문법을 지원합니다.

- 설치만 하면 `.sql`, `.trino` 파일에 바로 적용됩니다.
- 공백과 줄바꿈을 정리하고 대소문자를 맞춥니다. 별칭 앞에 생략된 `AS`와 문장 끝에 빠진 `;`를 넣고 `INT`는 `INTEGER`로, `!=`는 `<>`로 바꿉니다. 공백과 줄바꿈 정리를 뺀 나머지는 설정에서 끌 수 있습니다. SQL의 의미는 바꾸지 않습니다.
- 문법에 맞지 않는 문장은 그대로 두고 편집기에 위치를 표시합니다. 바로 위에 `-- [renkov error] 3:15 unexpected ')'` 같은 주석도 넣고 오류를 고치면 지웁니다.
- `-- renkov: ignore` 주석 바로 아래의 문장, 컬럼, 조건 등은 포맷하지 않습니다. 구간은 `-- renkov: ignore-start`와 `-- renkov: ignore-end`로 표시합니다.
- `-- renkov: wrap fill`, `wrap 3`, `wrap keep` 주석을 목록, 함수 인자, `AND`나 `OR` 조건의 첫 값 윗줄에 달아 줄 나누는 방식을 정할 수 있습니다.
- 선택한 부분만 포맷할 수도 있습니다(선택 영역 서식).

`renkov.`으로 시작하는 설정에서 줄 너비, 들여쓰기, 대소문자, 콤마 위치, 타입 이름, 그리고 `SELECT`부터 `CREATE TABLE`, 함수 정의까지 줄을 나누는 방식을 하나씩 바꿀 수 있습니다. 저장 시 포맷을 끄려면 `"[sql]": { "editor.formatOnSave": false }`를 설정합니다.

모든 설정과 줄을 나누는 규칙, DBeaver 플러그인은 [GitHub](https://github.com/anarchy54/renkov#readme)에 있습니다. Trino의 공식 프로젝트가 아닙니다.
