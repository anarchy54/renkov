# renkov

Trino SQL 포맷터입니다. Rust로 만든 코어 하나를 VS Code 확장(WebAssembly), DBeaver 플러그인(Java), 명령줄 프로그램이 함께 씁니다.

- **Trino 문법 전체를 대상으로 합니다.** SELECT, INSERT/UPDATE/DELETE/MERGE, CREATE/ALTER/DROP, GRANT, `WITH FUNCTION`, `CREATE FUNCTION`(BEGIN/IF/CASE/LOOP/WHILE/REPEAT, `$$` Python 본문), `MATCH_RECOGNIZE`, `JSON_TABLE`, `PIVOT`, 윈도 함수, 람다 등
- **SQL의 의미를 바꾸지 않습니다.** 공백과 줄바꿈, 키워드·타입·함수 이름의 대소문자만 바꾸고, 별칭 앞에 생략된 `AS`와 문장 끝에 빠진 `;`를 넣습니다. 문장마다 포맷 전후의 토큰과 주석을 비교하고, 다르면 원본을 그대로 둡니다.
- **틀린 SQL은 건드리지 않습니다.** 문법에 맞지 않는 문장만 원본대로 두고 위치를 알려 줍니다. 나머지 문장은 포맷합니다.
- **템플릿을 이해합니다.** `${var}`, `{{ ref('x') }}`, `{% if %}`, `:param`, `?`, DBeaver의 `@set`

```sql
-- 전
with a as (select id, count(*) filter (where x>1) cnt from t left join u on t.id=u.id and u.dt = date '2024-01-01' where 1=1 and (x = 1 or y in (1,2,3)) group by 1) select * from a;

-- 후
WITH
    a AS (
        SELECT
            id,
            count(*) FILTER (WHERE x > 1) AS cnt
        FROM
            t
            LEFT JOIN u
                ON t.id = u.id
                AND u.dt = DATE '2024-01-01'
        WHERE
            1 = 1
            AND (x = 1 OR y IN (1, 2, 3))
        GROUP BY 1
    )
SELECT
    *
FROM
    a;
```

더 많은 예는 [`testdata`](testdata)의 `*.out.sql`에 있습니다.

## VS Code

1. [릴리즈](https://github.com/anarchy54/renkov/releases)에서 `renkov.vsix`를 받습니다.
2. 확장 화면의 `…` 메뉴에서 **VSIX에서 설치...** 를 선택합니다. 또는 `code --install-extension renkov.vsix`

설치하면 `.sql` 파일을 저장할 때 자동으로 포맷됩니다. 따로 설정할 것은 없습니다. 자동 포맷을 끄려면 설정에 다음을 넣습니다.

```json
"[sql]": { "editor.formatOnSave": false }
```

`[sql]`에 다른 기본 포맷터를 이미 지정했다면 `"editor.defaultFormatter": "anarchy54.renkov"`로 바꿔야 합니다.

| 설정 | 기본값 | 값 |
| --- | --- | --- |
| `renkov.lineWidth` | `80` | 20 ~ 1000 (한글은 두 칸) |
| `renkov.indentWidth` | `4` | 1 ~ 16 |
| `renkov.useTabs` | `false` | |
| `renkov.keywordCase` | `upper` | `upper`, `lower`, `preserve` |
| `renkov.typeCase` | `upper` | `upper`, `lower`, `preserve` |
| `renkov.functionCase` | `lower` | `upper`, `lower`, `preserve` |
| `renkov.commaStyle` | `trailing` | `trailing`, `leading` |
| `renkov.breakSelect` | `true` | 컬럼이 하나여도 `SELECT` 아래 줄에 씁니다 |
| `renkov.breakFrom` | `true` | 테이블이 하나여도 `FROM` 아래 줄에 씁니다 |
| `renkov.breakWhere` | `true` | 조건이 짧아도 `WHERE`와 `HAVING` 아래 줄에 씁니다 |
| `renkov.breakCase` | `true` | 짧아도 `CASE ... END`를 여러 줄로 나눕니다 |
| `renkov.breakLists` | `true` | `IN (...)`, `ARRAY[...]` 같은 값 목록이 줄 너비를 넘으면 한 줄에 하나씩 씁니다. 끄면 한 줄에 들어가는 만큼 채웁니다 |
| `renkov.addAs` | `true` | `AS`가 생략된 별칭에 `AS`를 넣습니다 |
| `renkov.addSemicolon` | `true` | 끝에 `;`가 없는 문장에 `;`를 넣습니다. Jinja 템플릿이 있는 파일(dbt)에는 넣지 않습니다 |
| `renkov.showProblems` | `true` | 포맷하지 못한 문장 표시 |

긴 함수 호출은 덜 나누는 방법부터 차례로 시도합니다.

```sql
SELECT
    -- 별칭만 넘치면 별칭을 내립니다.
    max_by(orders.customer_name, orders.created_at)
        AS name_of_the_customer_of_the_last_order,
    -- 호출이 길면 인자를 한 줄에 모아 내립니다.
    max_by(
        orders_archive.customer_full_name, orders_archive.created_at_timestamp
    ) AS last_customer,
    -- 인자 안에 다른 호출이 있거나 한 줄에 안 들어가면 하나씩 나눕니다.
    coalesce(
        max_by(orders.customer_name, orders.created_at),
        max_by(orders.guest_name, orders.created_at),
        'unknown'
    ) AS last_name,
    -- FILTER와 OVER는 괄호 안을 내립니다.
    row_number() OVER (
        PARTITION BY customer_id ORDER BY created_at DESC
    ) AS newest_order_rank
FROM
    orders;
```

## 포맷하지 않을 부분 표시하기

주석으로 표시한 부분은 원본을 한 글자도 바꾸지 않습니다. 주석은 한 줄을 혼자 차지해야 합니다.

```sql
SELECT
    a.id,
    -- renkov: ignore
    (a.x*0.3 + a.y*0.7)
      / nullif(a.z, 0)   as score, -- 이 컬럼만 그대로 둡니다
    a.name
FROM
    t AS a
WHERE
    -- renkov: ignore-start
    a.x>10   and a.y>20
    and a.z  <5                    -- 이 구간만 그대로 둡니다
    -- renkov: ignore-end
    AND a.w = 1;
```

`-- renkov: ignore`는 바로 아래에서 시작하는 것 하나에 적용됩니다.

| 주석 위치 | 그대로 두는 범위 |
| --- | --- |
| 문장 위 | 문장 전체 |
| 컬럼, `GROUP BY` 항목, 함수 인자 같은 목록의 항목 위 | 그 항목 |
| 조건이나 `AND`, `OR` 위 | 그 조건 하나 |
| `FROM`, `WHERE`, `GROUP BY`, `ORDER BY`, `LIMIT` 등의 위 | 그 절 전체 |
| `JOIN` 위 | 그 조인과 `ON` 조건 |
| CTE 이름 위 | 그 CTE 전체 |
| 괄호 안의 `SELECT` 위 | 그 서브쿼리 전체 |
| `WHEN`, `ELSE` 위 | 그 분기 |
| 함수의 `RETURN`, `BEGIN` 위 | 함수 구현부 전체 |

- `-- renkov: ignore-start`와 `-- renkov: ignore-end` 사이는 항목이나 조건의 경계와 맞지 않아도, 여러 문장에 걸쳐도 그대로 둡니다. `ignore-end`가 없으면 파일 끝까지 그대로 둡니다.
- 식 중간처럼 따로 떼어 낼 것이 없는 곳에 쓰거나 다른 코드와 같은 줄에 쓰면 그 문장 전체를 그대로 둡니다.
- 뒤에 이유를 적어도 됩니다. 예: `-- renkov: ignore 손으로 정렬함`
- DBeaver에서 **Format active query only** 가 켜져 있으면 커서가 있는 쿼리만 포맷터로 전달되어 문장 위의 주석이 빠질 수 있습니다. 이때는 이 옵션을 끕니다.

## 목록 배치 정하기

목록이 `lineWidth`를 넘으면 한 줄에 하나씩 씁니다. 다르게 놓고 싶은 목록이 있으면 첫 값 바로 윗줄에 주석을 답니다.

```sql
SELECT
    *
FROM
    t
WHERE
    x IN (
        -- renkov: list fill
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n',
        'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z'
    )
GROUP BY
    -- renkov: list 3
    1, 2, 3,
    4, 5
```

| 주석 | 배치 |
| --- | --- |
| `-- renkov: list fill` | `lineWidth`까지 한 줄에 여러 개를 채우고 넘칠 때만 줄을 바꿉니다 |
| `-- renkov: list 3` | 한 줄에 3개씩 열을 맞춥니다. 1이면 짧은 목록도 한 줄에 하나씩 씁니다 |
| `-- renkov: list keep` | 직접 나눈 줄바꿈과 간격을 그대로 둡니다 |

- 주석은 괄호나 `GROUP BY` 같은 키워드의 다음 줄에 혼자 있어야 하고, 그 목록 하나에만 적용됩니다.
- 우선순위는 다음과 같습니다.
  1. `ignore`, `ignore-start`와 `ignore-end` 사이: 원본 그대로 두고 `list` 주석도 무시합니다.
  2. `list` 주석: 설정보다 우선합니다. `list 3`은 `lineWidth`를 넘더라도 한 줄에 3개씩 놓습니다.
  3. `breakLists` 설정: 켜져 있으면 `lineWidth`를 넘을 때 한 줄에 하나씩, 꺼져 있으면 `list fill`처럼 채웁니다.
- 목록 안의 다른 목록에는 바깥쪽 주석이 적용되지 않습니다. 바깥쪽이 `list keep`이면 안쪽도 그대로 둡니다.
- `IN (...)`, `ARRAY[...]`, `SELECT`, `GROUP BY`, `ORDER BY`, `PARTITION BY`, `INSERT`의 컬럼 목록에서 쓸 수 있습니다. 함수 인자에는 적용되지 않습니다.

## DBeaver

플러그인으로 설치합니다. exe나 DLL이 없는 순수 Java 플러그인입니다. DBeaver 26.3에서 설치와 동작을 확인했습니다.

1. [릴리즈](https://github.com/anarchy54/renkov/releases)에서 `renkov-dbeaver.zip`을 받습니다. 압축은 풀지 않습니다.
2. DBeaver 메뉴에서 **Help > Install New Software...** 를 열고 **Add... > Archive...** 로 zip을 고릅니다.
3. `renkov`에 체크합니다. 회사 네트워크에서 외부 접속이 막혀 있으면 아래쪽 **Contact all update sites...** 의 체크를 끕니다.
4. **Next**, **Finish** 를 차례로 누릅니다. 플러그인에 서명이 없으므로 신뢰할지 묻는 창이 나옵니다. **Unsigned** 에 체크하고 **Trust Selected** 를 누른 뒤 DBeaver를 다시 시작합니다.
5. 설정(Preferences)의 **Editors > SQL Editor > Formatting** 에서 **Formatter** 를 `Renkov (trino)`로 바꿉니다. 커서가 있는 쿼리만이 아니라 스크립트 전체를 포맷하려면 **Format active query only** 의 체크를 끕니다.

SQL 편집기에서 `Ctrl+Shift+F`(macOS는 `Cmd+Shift+F`)를 누르면 포맷됩니다. 최신 DBeaver에는 저장할 때 포맷하는 **Format SQL on save** 옵션도 있습니다.

포맷터로 `Renkov (trino)`를 고르면 바로 아래에 옵션이 나타납니다. 바꾸면 미리보기에 바로 반영되고, DBeaver를 다시 시작하지 않아도 됩니다.

옵션은 홈 폴더(Windows는 `C:\Users\이름`)의 `renkov.properties` 파일에 저장됩니다. 이 파일을 직접 고치거나 다른 PC로 복사해도 됩니다. 위 표의 VS Code 설정을 모두 쓸 수 있고(`showProblems` 제외), 이름은 `lineWidth`를 `line-width`로 바꾸는 식으로 적습니다. 모르는 이름이나 잘못된 값은 무시합니다.

```properties
line-width=120
keyword-case=lower
comma-style=leading
break-select=false
```

DBeaver에서는 기본적으로 `;`를 넣지 않습니다. DBeaver는 보통 커서가 있는 쿼리를 `;` 없이 플러그인에 넘겨주는데, 플러그인은 뒤에 `;`가 이미 있는지 알 수 없어 `;;`가 될 수 있기 때문입니다. **Format active query only** 를 끄고 항상 스크립트 전체를 포맷한다면 켤 수 있습니다.

### 플러그인을 설치할 수 없을 때

`External formatter`로도 쓸 수 있습니다. **Command line** 에 다음 중 하나를 넣고 **Use temp file** 은 끈 상태로 둡니다. 경로는 **큰따옴표로 감싸야** 합니다. 따옴표가 없으면 DBeaver가 Windows 경로의 `\t`, `\n`을 잘못 읽습니다.

- 릴리즈의 `renkov-dbeaver.jar`를 DBeaver에 들어 있는 Java로 실행: `"C:\Program Files\DBeaver\jre\bin\java.exe" -jar "C:\tools\renkov-dbeaver.jar"`
- 릴리즈의 `renkov-windows-x64.zip`에 든 실행 파일: `"C:\tools\renkov.exe"`

옵션은 뒤에 붙입니다. 예: `--keyword-case lower --comma-style leading`

## 명령줄

```sh
renkov < query.sql          # 표준 입력을 포맷해 출력
renkov --write a.sql b.sql  # 파일을 직접 수정
renkov --check *.sql        # 포맷이 안 된 파일이 있으면 종료 코드 1
renkov --help
```

표준 입력은 스크립트의 일부일 수 있어서 `;`를 넣지 않습니다. `--add-semicolon true`를 주면 넣습니다.

## 개발

| 경로 | 내용 |
| --- | --- |
| `crates/core` | 토크나이저, 파서, 출력기 (외부 의존성 없음) |
| `crates/cli` | 명령줄 프로그램 |
| `crates/wasm` | VS Code 확장과 DBeaver 플러그인에 들어가는 WebAssembly |
| `vscode` | VS Code 확장 |
| `dbeaver` | DBeaver 플러그인. 빌드할 때 [Chicory](https://chicory.dev)가 WebAssembly를 Java 바이트코드로 바꿉니다 |
| `tools/verify` | Trino 공식 파서를 이용한 검증 |

```sh
cargo test                               # UPDATE=1을 주면 testdata의 기대 결과를 다시 씁니다
cargo build --release -p renkov-cli
(cd vscode && npm install && npm run package && npm test)
cargo build --profile jar --target wasm32-unknown-unknown -p renkov-wasm
mvn -f dbeaver/pom.xml package && python3 dbeaver/package.py   # JDK 11 이상
```

[릴리즈 페이지](https://github.com/anarchy54/renkov/releases/new)에서 `v0.2.0` 같은 새 태그로 릴리즈를 게시하거나 그런 태그를 푸시하면, GitHub Actions가 VS Code 확장, DBeaver 플러그인, Windows 실행 파일을 빌드하고 테스트한 뒤 릴리즈에 올립니다.

### Trino 공식 파서로 검증하기

`tools/verify`는 Trino 저장소의 문서와 테스트에서 SQL을 모으고, 포맷 전후의 구문 트리가 같은지 Trino 공식 파서로 확인합니다. JDK 25와 Maven이 필요합니다.

```sh
tools/verify/run.sh path/to/trino
```

새 Trino 버전의 키워드는 `python3 tools/gen_keywords.py path/to/SqlBase.g4 > crates/core/src/keywords.rs`로 반영합니다.
