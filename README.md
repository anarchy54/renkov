<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo-horizontal-dark.svg">
    <img src="brand/logo-horizontal-light.svg" alt="Renkov" width="432" height="90">
  </picture>
</p>

<h1 align="center">Renkov</h1>

Renkov는 Trino SQL 포맷터입니다. VS Code 확장(WebAssembly), DBeaver 플러그인(Java), 명령줄 프로그램이 Rust로 만든 코어 하나를 함께 씁니다.

A formatter for [Trino](https://trino.io) SQL: queries, DDL, DML, `WITH FUNCTION`, SQL routines, `MATCH_RECOGNIZE` and templates. It runs in VS Code (format on save), in DBeaver (a pure Java plugin) and on the command line, with options for line width, indentation, letter case, commas and where clauses break. The rest of this page is in Korean; the tables of [options](#설정) list the names and defaults.

| 설치와 사용 | SQL에 쓰는 주석 | 설정과 그 밖의 내용 |
| --- | --- | --- |
| [웹 페이지](#웹-페이지) (설치 없이 사용) | [포맷하지 않을 부분 표시하기](#포맷하지-않을-부분-표시하기) | [줄을 나누는 규칙](#줄을-나누는-규칙) |
| [VS Code](#vs-code) | [줄 나누는 방식 정하기](#줄-나누는-방식-정하기) | [설정](#설정) |
| [DBeaver](#dbeaver) | [문법 오류 주석](#문법-오류-주석) | [개발](#개발) |
| [명령줄](#명령줄) | | [변경 기록](CHANGELOG.md) |

포맷하기 전:

```sql
with a as (select id, count(*) filter (where x>1) cnt from t
left join u on t.id=u.id and u.dt = date '2024-01-01'
where 1=1 and (x = 1 or y in (1,2,3)) group by 1) select * from a;
```

포맷한 후:

```sql
WITH
    a AS (
        SELECT
            id,
            count(*) FILTER (WHERE x > 1) AS cnt
        FROM
            t
            LEFT JOIN u ON
                t.id = u.id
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

## 특징

- SQL의 의미는 바꾸지 않습니다. 문장마다 포맷 전후의 토큰과 주석을 비교해서 다르면 원본을 그대로 둡니다.

- 공백과 줄바꿈을 정리하고 키워드, 타입, 함수 이름의 대소문자를 맞춥니다. 별칭 앞에 생략된 `AS`와 문장 끝에 빠진 `;`를 넣고 `INT` 같은 타입 이름은 `INTEGER`로, `!=`는 `<>`로 바꿉니다. 공백과 줄바꿈 정리를 뺀 나머지는 [설정](#설정)에서 끌 수 있습니다.

- 문법에 맞지 않는 문장은 원본대로 두고 바로 위에 오류의 위치와 내용을 [주석](#문법-오류-주석)으로 알려 줍니다. 나머지 문장은 포맷합니다.

- 명령줄 프로그램으로 620KB짜리 SQL을 포맷하는 데 0.1초가 걸리지 않습니다(Linux x64에서 측정).

다음과 같은 Trino 문법을 지원합니다.

| 종류 | 문법 |
| --- | --- |
| 쿼리 | `SELECT`, `MATCH_RECOGNIZE`, `JSON_TABLE`, `PIVOT`, 윈도 함수, 람다 등 |
| DML | `INSERT`, `UPDATE`, `DELETE`, `MERGE` |
| DDL과 권한 | `CREATE`, `ALTER`, `DROP`, `GRANT` |
| 함수 | `WITH FUNCTION`, `CREATE FUNCTION`(`BEGIN`, `IF`, `CASE`, `LOOP`, `WHILE`, `REPEAT`, `$$` Python 본문) |
| 템플릿 등 | `${var}`, `{{ ref('x') }}`, `{% if %}`, `:param`, `?`, DBeaver의 `@set` |

## 웹 페이지

https://anarchy54.github.io/renkov/ 을 열면 설치하지 않고 브라우저에서 SQL을 포맷할 수 있습니다. 릴리즈할 때마다 새 버전으로 바뀝니다.

인터넷 없이 쓰려면 [`gh-pages` 브랜치의 `index.html`](https://github.com/anarchy54/renkov/blob/gh-pages/index.html)에서 파일을 내려받아 더블 클릭합니다. 오른쪽 위의 내려받기 버튼(**Download raw file**)을 누르면 됩니다. 파일 하나에 포맷터가 모두 들어 있습니다.

- SQL은 페이지 밖으로 나가지 않고 저장되지도 않습니다. 페이지의 보안 정책(CSP)이 네트워크 요청을 막습니다. 설정만 그 브라우저에 저장합니다.

- 결과 위의 눈금자에서 반원을 끌면 줄 너비(`lineWidth`)가 바뀝니다.

- 설정은 VS Code와 같습니다. 지금 입력한 SQL의 결과를 바꿀 수 있는 것만 골라 보여 주고 설정을 바꾸면 달라진 줄을 표시합니다.

- **옮기기** 에서 바꾼 설정을 VS Code, DBeaver, 명령줄의 형식으로 복사하거나 가져옵니다.

- 결과는 `Ctrl+Enter`로 복사합니다.

## VS Code

확장 화면에서 `renkov`를 검색해 설치합니다. [Marketplace 페이지](https://marketplace.visualstudio.com/items?itemName=anarchy54.renkov)에서 설치하거나 `code --install-extension anarchy54.renkov`를 실행해도 됩니다.

Marketplace에 접속할 수 없으면 [릴리즈](https://github.com/anarchy54/renkov/releases)에서 `renkov.vsix`를 받고 확장 화면의 점 세 개(`...`) 메뉴에서 **VSIX에서 설치...** 를 선택합니다.

설치하면 따로 설정하지 않아도 `.sql` 파일을 저장할 때 자동으로 포맷됩니다. 자동 포맷을 끄려면 설정에 다음을 넣습니다.

```json
"[sql]": { "editor.formatOnSave": false }
```

`[sql]`에 다른 기본 포맷터를 이미 지정했다면 `"editor.defaultFormatter": "anarchy54.renkov"`로 바꿔야 합니다.

바꿀 수 있는 항목은 모두 [설정](#설정)에 있습니다. 설정 화면에서 `renkov`를 검색하면 종류별로 묶여 나옵니다.

## DBeaver

플러그인으로 설치합니다. exe나 DLL이 없는 순수 Java 플러그인입니다. DBeaver 26.3에서 설치와 동작을 확인했습니다.

### 플러그인 설치

1. DBeaver 메뉴에서 **Help > Install New Software...** 를 열고 **Add...** 를 누릅니다.

2. Name에 `Renkov`, Location에 `https://anarchy54.github.io/renkov/`를 넣고 **Add** 를 누릅니다.

   이 주소에 접속할 수 없으면 [릴리즈](https://github.com/anarchy54/renkov/releases)에서 받은 `renkov-dbeaver.zip`을 압축된 그대로 **Archive...** 로 고릅니다.

3. **Renkov** 에 체크합니다.

   회사 네트워크에서 외부 접속이 막혀 있으면 아래쪽 **Contact all update sites...** 의 체크를 끕니다.

4. **Next**, **Finish** 를 차례로 누르고 이어서 나오는 창을 확인한 뒤 DBeaver를 다시 시작합니다.

   - 주소를 신뢰할지 묻는 창(**Trust Authorities**)이 나오면 주소에 체크하고 **Trust Selected** 를 누릅니다.
   - 플러그인에 서명이 없으므로 서명을 확인하는 창에서 **Unsigned** 에 체크하고 **Trust Selected** 를 누릅니다.

5. 설정(Preferences)에서 포맷터를 바꿉니다.

   - 위치: **Editors > SQL Editor > Formatting** (한국어 화면에서는 **편집기 > SQL 편집기 > SQL 포맷**)
   - **Formatter** (**포맷터**)를 `Renkov (trino)`로 바꿉니다.
   - 스크립트 전체를 포맷하려면 **Format active query only** (**활성 쿼리만 서식 지정**)의 체크를 끕니다. 켜져 있으면 커서가 있는 쿼리만 포맷합니다.

### 플러그인 업데이트

1. **Help > Installation Information** 의 **Installed Software** 탭에서 **Renkov: Trino SQL Formatter** 를 고르고 **Update...** 를 누릅니다.

2. 처음 설치할 때처럼 **Unsigned** 에 체크하고 **Trust Selected** 를 누른 뒤 DBeaver를 다시 시작합니다.

**Check for Updates** 는 DBeaver 자체만 확인합니다. zip으로 설치했다면 먼저 위 주소를 한 번 추가합니다.

### DBeaver에서 포맷하기

SQL 편집기에서 `Ctrl+Shift+F`(macOS는 `Cmd+Shift+F`)를 누르면 포맷됩니다. 최신 DBeaver에는 저장할 때 포맷하는 **Format SQL on save** 옵션도 있습니다.

DBeaver에서는 기본적으로 `;`를 넣지 않습니다. 커서가 있는 쿼리만 포맷할 때는 뒤에 `;`가 이미 있는지 알 수 없어서 `;;`가 될 수 있기 때문입니다. **Format active query only** 를 끄고 항상 스크립트 전체를 포맷한다면 켤 수 있습니다.

### DBeaver에서 옵션 바꾸기

포맷터로 `Renkov (trino)`를 고르면 바로 아래에 옵션이 종류별 탭으로 나타납니다. 바꾸면 미리보기에 바로 반영되지만 **Apply** 나 **Apply and Close** 를 눌러야 저장됩니다.

옵션은 홈 폴더(Windows는 `C:\Users\이름`)의 `renkov.properties` 파일에 저장되므로 이 파일을 직접 고치거나 다른 PC로 복사해도 됩니다. 쓸 수 있는 이름은 [설정](#설정)에 있고 모르는 이름이나 잘못된 값은 무시합니다.

```properties
line-width=120
keyword-case=lower
comma-style=leading
break-select=false
```

### 플러그인을 설치할 수 없을 때

`External formatter`로도 쓸 수 있습니다. **Command line** 에 다음 중 하나를 넣고 **Use temp file** 은 꺼 둡니다.

릴리즈의 `renkov-dbeaver.jar`를 DBeaver에 들어 있는 Java로 실행:

```
"C:\Program Files\DBeaver\jre\bin\java.exe" -jar "C:\tools\renkov-dbeaver.jar"
```

릴리즈의 `renkov-windows-x64.zip`에 들어 있는 실행 파일:

```
"C:\tools\renkov.exe"
```

경로는 큰따옴표로 감싸야 합니다.

옵션은 뒤에 붙입니다. 예: `--keyword-case lower --comma-style leading`

## 명령줄

```sh
renkov < query.sql          # 표준 입력을 포맷해 출력
renkov --write a.sql b.sql  # 파일을 직접 수정
renkov --check *.sql        # 포맷이 안 된 파일이 있으면 종료 코드 1
renkov --help
```

표준 입력은 스크립트의 일부일 수 있어서 `;`를 넣지 않습니다. `--add-semicolon true`를 주면 넣습니다.

문법에 맞지 않는 문장은 표준 오류로도 알려 줍니다. 여기에 나오는 줄과 열은 포맷하기 전 파일을 기준으로 합니다.

## 포맷하지 않을 부분 표시하기

주석으로 표시한 부분은 원본을 한 글자도 바꾸지 않습니다. 주석은 다른 코드 없이 한 줄에 따로 써야 합니다.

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

`-- renkov: ignore`는 바로 아래에서 시작하는 문장, 항목, 절 등 하나에만 적용됩니다.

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

- `-- renkov: ignore-start`와 `-- renkov: ignore-end` 사이는 항목이나 조건의 경계와 맞지 않거나 여러 문장에 걸쳐 있어도 그대로 둡니다. `ignore-end`가 없으면 파일 끝까지 그대로 둡니다.

- 식 중간처럼 일부만 떼어 낼 수 없는 곳에 쓰거나 다른 코드와 같은 줄에 쓰면 그 문장 전체를 그대로 둡니다.

- 뒤에 이유를 적어도 됩니다. 예: `-- renkov: ignore 손으로 정렬함`

## 줄 나누는 방식 정하기

콤마로 이어지는 목록이나 함수 인자를 다르게 배치하고 싶으면 첫 값 바로 윗줄에 `wrap` 주석을 답니다.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;주&#8288;석&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 배치 |
| --- | --- |
| `-- renkov: wrap fill` | `lineWidth`까지 한 줄에 여러 개를 채웁니다. 남은 자리에 들어가지 않는 항목은 쪼개지 않고 통째로 다음 줄에 씁니다 |
| `-- renkov: wrap 3` | 한 줄에 3개씩 열을 맞춥니다. 1이면 짧은 목록도 한 줄에 하나씩 씁니다 |
| `-- renkov: wrap keep` | 직접 나눈 줄바꿈과 간격을 그대로 둡니다 |

```sql
SELECT
    coalesce(
        -- renkov: wrap 2
        home_phone, home_phone_note,
        work_phone, work_phone_note
    ) AS phone
FROM
    t
WHERE
    x IN (
        -- renkov: wrap fill
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n',
        'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z'
    )
GROUP BY
    -- renkov: wrap 3
    1, 2, 3,
    4, 5
```

`AND`, `OR`로 이어지는 조건에도 씁니다. 첫 조건 바로 윗줄에 주석을 답니다.

```sql
SELECT
    *
FROM
    orders
WHERE
    -- renkov: wrap 2
    created_at >= DATE '2026-01-01' AND created_at < DATE '2026-02-01'
    AND amount >= 1000              AND amount < 50000
    AND (
        -- renkov: wrap fill
        region = 'KR' OR region = 'JP' OR region = 'US' OR region = 'DE'
        OR region = 'FR'
    )
```

주석은 괄호나 `GROUP BY`, `WHERE` 같은 키워드의 다음 줄에 따로 써야 하고 그 목록이나 조건 하나에만 적용됩니다. 목록 안의 다른 목록에는 바깥쪽 주석이 적용되지 않습니다. 다만 바깥쪽이 `wrap keep`이면 안쪽도 그대로 둡니다.

### wrap 주석을 쓸 수 있는 곳

**목록**

- `IN (...)`, `ARRAY[...]`, `ROW(...)`, `(a, b)`, `VALUES`
- `SELECT`, `GROUP BY`, `ORDER BY`, `PARTITION BY`, `SET`, `INSERT`의 컬럼 목록
- 함수 인자. 이름 붙은 인자(`a => 1`)와 JSON 함수, `DISTINCT`가 있는 집계 함수에서도 마찬가지입니다. 집계 함수 안의 `ORDER BY`는 인자 다음 줄에 따로 놓습니다.

**조건**

- `WHERE`, `HAVING`, `ON`, `FILTER (WHERE ...)`, 괄호로 묶은 조건
- `CASE`와 `MERGE`의 `WHEN`, 함수의 `IF`, `WHILE`, `UNTIL`

줄은 `AND`, `OR` 앞에서 나누고 `BETWEEN a AND b`는 조건 하나로 셉니다. `AND`와 `OR`가 섞여 있으면 `OR`로 나뉜 조건을 셉니다.

**쓸 수 없는 곳**

`CREATE TABLE`의 컬럼, `WITH (...)` 속성, 타입, 함수의 매개변수처럼 위에 없는 곳이나 `CAST`처럼 콤마 목록이 아닌 곳에 쓰면 일반 주석으로 보고 배치를 바꾸지 않습니다.

### 주석과 설정의 우선순위

1. `ignore`, `ignore-start`와 `ignore-end` 사이: 원본 그대로 두고 `wrap` 주석도 무시합니다.

2. `wrap` 주석: 설정보다 우선합니다. `wrap 3`은 `lineWidth`를 넘더라도 한 줄에 3개씩 놓습니다.

3. `breakLists` 설정: 켜져 있으면 `lineWidth`를 넘을 때 한 줄에 하나씩 쓰고 꺼져 있으면 `wrap fill`처럼 채웁니다. 함수 인자에는 `breakArguments`, 조건에는 `breakConditions`와 `breakWhen` 설정이 적용됩니다.

## 문법 오류 주석

Trino 문법에 맞지 않아 포맷하지 못한 문장 바로 위에는 오류의 위치와 내용이 주석으로 들어갑니다.

```sql
SELECT
    1;

-- [renkov error] 5:15 unexpected ';', expected name
select a from ;
```

- `5:15`는 포맷한 결과에서 오류가 난 곳의 줄과 열입니다. DBeaver에서 선택한 부분이나 쿼리 하나만 포맷하면 그 부분의 첫 줄부터 셉니다.

- 다시 포맷하면 새 내용으로 바뀌고 문법을 고치면 사라집니다. 직접 지울 필요가 없습니다.

- `-- renkov:`로 시작하는 주석은 포맷터에 내리는 지시이고 `-- [renkov error]`는 포맷터가 남기는 알림입니다. 알림은 포맷할 때 지워지므로 이 형식으로 메모를 적지 마세요.

- Jinja 템플릿이 있는 파일(dbt)과 `-- renkov: ignore`로 제외한 문장에는 넣지 않습니다.

- `addErrorComments` 설정으로 끌 수 있습니다. 꺼도 이미 들어간 주석은 다음에 포맷할 때 지웁니다.

## 설정

설정 이름은 VS Code, DBeaver, 명령줄에서 모두 같고 적는 형식만 다릅니다. 아래 표에는 두 형식을 위아래로 적었습니다.

| 쓰는 곳 | 형식 | 예 |
| --- | --- | --- |
| VS Code | 앞에 `renkov.`을 붙입니다 | `"renkov.lineWidth": 120` |
| DBeaver의 `renkov.properties` | `line-width`처럼 씁니다 | `line-width=120` |
| 명령줄 | `line-width`처럼 씁니다 | `--line-width 120` |

기본값은 어디서나 같고 `addSemicolon`만 DBeaver와 표준 입력에서 꺼져 있습니다.

설정은 종류별로 나눠 적었습니다.

- [줄과 들여쓰기](#줄과-들여쓰기)
- [대소문자와 표기](#대소문자와-표기)
- [쿼리의 줄바꿈](#쿼리의-줄바꿈)
- [식의 줄바꿈](#식의-줄바꿈)
- [DDL, DML, 함수의 줄바꿈](#ddl-dml-함수의-줄바꿈)
- [편집기](#편집기)

### 줄을 나누는 규칙

기본 설정에서는 다음 네 가지 규칙에 따라 줄을 나눕니다. 표의 설정은 이 모양을 바꾸는 설정입니다.

#### 1. 절은 키워드 뒤에서 줄을 바꾸고 내용을 한 단계 들여 씁니다

항목이 하나뿐이거나 짧아도 마찬가지입니다.

| 구문 | 설정 |
| --- | --- |
| `WITH` | `breakWith` |
| `SELECT` | `breakSelect` |
| `FROM` | `breakFrom` |
| `WHERE`, `HAVING` | `breakWhere` |
| `VALUES` | `breakValues` |
| `SET`, `WITH SESSION`, `WINDOW`, `MEASURES`, `SUBSET`, `DEFINE` | `breakSet` |
| `CREATE TABLE`의 컬럼 정의 | `breakColumns` |
| `WITH (...)` 속성 | `breakProperties` |
| `MERGE`의 `THEN` | `breakMerge` |
| 서브쿼리 | `breakSubqueries` |
| `CASE ... END` | `breakCase` |
| `MATCH_RECOGNIZE`, `PIVOT`, `JSON_TABLE`, `NEAREST` | `breakTableFunctions` |
| 함수 정의 | `breakFunctions` |

`WHERE`, `HAVING`, `ON`의 조건이 2개 이상이면 한 줄에 하나씩 씁니다(`breakConditions`).

#### 2. 나머지는 줄 너비를 넘을 때만 나눕니다

나눈 모양은 1번과 같습니다. 키워드 뒤에서 줄을 바꾸고 내용을 아래에 들여 씁니다.

| 구문 | 설정 |
| --- | --- |
| `GROUP BY`, `ORDER BY` | `breakGroupBy` |
| 조건이 하나인 `ON` | `breakOn`, `onStyle` |
| `WHEN`, `IF`, `FILTER` 등에서 `AND`, `OR`로 이어지는 조건 | `breakWhen` |
| 함수의 `RETURN` | `breakReturn` |
| `SET SESSION` | 없음 |

#### 3. 괄호는 줄 끝에서 열고 그 줄이 시작한 위치에 맞춰 닫습니다

그 사이의 내용은 한 단계 들여 쓰고 뒤에 이어지는 `AS`, `ON`, `OVER`, `THEN`은 닫는 괄호와 같은 줄에 둡니다(`breakClosingThen`).

| 구문 | 설정 |
| --- | --- |
| 함수 호출, `OVER (...)`, `FILTER (...)` | `breakArguments` |
| `IN (...)`, `ARRAY[...]` 같은 값 목록 | `breakLists` |
| 괄호로 묶은 조건 | `breakParentheses` |
| 컬럼 정의 안의 `WITH (...)`, 이름만 있는 컬럼 목록 | 없음 |

- `ON`과 `WHEN` 뒤의 조건 전체가 괄호로 묶여 있으면 `ON (`, `WHEN (` 뒤에서 줄을 바꿉니다.
- `DECIMAL(38, 0)` 같은 타입은 나누지 않습니다.

#### 4. 식의 중간에서 나눌 때는 이어지는 연산자나 키워드를 다음 줄 맨 앞에 들여 씁니다

| 구문 | 설정 |
| --- | --- |
| `AND`, `OR`와 `+`, `-`, `\|\|` 같은 연산자. 하나라도 나누면 모두 나눕니다 | `breakOperators` |
| `=` 같은 비교, `BETWEEN`, `LIKE` | 없음 |
| `CASE` 식의 `THEN` | `breakThen`, `breakAllThen`, `thenStyle` |
| 별칭의 `AS` | `breakAlias` |
| 긴 컬럼 정의의 `COMMENT`, 긴 `ALTER TABLE`, `COMMENT ON`, `GRANT`의 뒷부분 | 없음 |

#### `break...` 설정을 끄면

짧은 것은 한 줄에 두고 줄 너비를 넘을 때 나눕니다. 다음 설정은 조금 다릅니다.

- `breakSelect`, `breakFrom`, `breakSet`은 꺼도 항목이 2개 이상이면 나눕니다.
- `breakWhen`, `breakParentheses`, `breakLists`, `breakArguments`, `breakAlias`, `breakReturn`은 줄 너비를 넘을 때 어떻게 나눌지를 정합니다.

`INSERT INTO t` 다음의 쿼리, `UNION`, `LIMIT`, `MERGE`의 `WHEN`처럼 새 절이 시작하는 곳은 설정과 관계없이 줄을 바꿉니다.

### 줄과 들여쓰기

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;설&#8288;정&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 기본값 | 뜻 |
| --- | --- | --- |
| `lineWidth`<br>`line-width` | `80` | 한 줄의 최대 너비, 20 ~ 1000. 한글은 두 칸으로 셉니다 |
| `indentWidth`<br>`indent-width` | `4` | 들여쓰기 한 단계의 칸 수, 1 ~ 16 |
| `useTabs`<br>`use-tabs` | `false` | 탭으로 들여 씁니다 |
| `commaStyle`<br>`comma-style` | `trailing` | 나뉜 목록의 콤마를 줄 끝(`trailing`) 또는 줄 앞(`leading`)에 둡니다 |

### 대소문자와 표기

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;설&#8288;정&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 기본값 | 뜻 |
| --- | --- | --- |
| `keywordCase`<br>`keyword-case` | `upper` | `SELECT` 같은 키워드의 대소문자입니다.<br>대문자(`upper`), 소문자(`lower`), 그대로(`preserve`) |
| `typeCase`<br>`type-case` | `upper` | `VARCHAR` 같은 타입의 대소문자입니다.<br>대문자(`upper`), 소문자(`lower`), 그대로(`preserve`) |
| `functionCase`<br>`function-case` | `lower` | `count` 같은 함수 이름의 대소문자입니다.<br>대문자(`upper`), 소문자(`lower`), 그대로(`preserve`) |
| `fullTypeNames`<br>`full-type-names` | `true` | 데이터 타입을 정식 이름으로 바꿉니다. 바꾸는 이름은 아래 표에 있습니다 |
| `addAs`<br>`add-as` | `true` | `AS`가 생략된 별칭에 `AS`를 넣습니다 |
| `standardOperators`<br>`standard-operators` | `true` | `!=`를 SQL 표준 연산자인 `<>`로 씁니다 |
| `addSemicolon`<br>`add-semicolon` | `true` | 끝에 `;`가 없는 문장에 `;`를 넣습니다. DBeaver와 표준 입력에서는 기본값이 `false`입니다.<br>Jinja 템플릿이 있는 파일(dbt)에는 넣지 않습니다 |
| `addErrorComments`<br>`add-error-comments` | `true` | 문법 오류로 포맷하지 못한 문장 위에 오류의 위치와 내용을 [주석](#문법-오류-주석)으로 씁니다.<br>꺼도 이미 넣은 주석은 지웁니다 |

`fullTypeNames`가 바꾸는 이름은 다음 네 가지뿐입니다.

| 원래 이름 | 바꾼 이름 |
| --- | --- |
| `INT` | `INTEGER` |
| `DOUBLE PRECISION` | `DOUBLE` |
| `ARRAY<T>` | `ARRAY(T)` |
| `MAP<K, V>` | `MAP(K, V)` |

타입 자리에서만 바꾸고 이름이 `int`인 컬럼, 별칭, 함수는 그대로 둡니다. `TIMESTAMP`를 `TIMESTAMP(3)`으로 쓰는 것처럼 생략된 정밀도를 채우지는 않습니다. `NUMERIC`이나 `STRING`처럼 Trino에 없는 타입 이름도 그대로 둡니다.

`standardOperators`는 `!=`만 바꿉니다. 문자열, 주석, 큰따옴표로 감싼 이름 안의 `!=`는 그대로 둡니다.

원본에 없는 괄호를 넣거나 있는 괄호를 빼지 않습니다. `ARRAY<T>`를 `ARRAY(T)`로 쓰는 것만 예외입니다(`fullTypeNames`).

### 쿼리의 줄바꿈

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;설&#8288;정&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 기본값 | 뜻 |
| --- | --- | --- |
| `breakWith`<br>`break-with` | `true` | CTE와 함수를 `WITH` 아래 줄에 들여 씁니다.<br>끄면 첫 항목을 `WITH`와 같은 줄에서 시작합니다 |
| `breakSelect`<br>`break-select` | `true` | 컬럼이 하나여도 `SELECT` 아래 줄에 씁니다 |
| `breakFrom`<br>`break-from` | `true` | 테이블이 하나여도 `FROM` 아래 줄에 씁니다 |
| `breakOn`<br>`break-on` | `false` | 짧아도 `ON`에서 항상 줄을 바꿉니다.<br>끄면 한 줄에 들어가는 조건 하나는 `JOIN`과 같은 줄에 둡니다 |
| `onStyle`<br>`on-style` | `trailing` | 나뉘는 `JOIN ... ON 조건`을 `ON` 뒤(`trailing`) 또는 `ON` 앞(`leading`)에서 나눕니다.<br>`trailing`은 조건을 모두 `ON` 아래 줄에 쓰고<br>`leading`은 `ON`과 첫 조건을 함께 `JOIN` 아래 줄에 씁니다.<br>`MERGE`의 `ON`도 같습니다 |
| `breakWhere`<br>`break-where` | `true` | 조건이 짧아도 `WHERE`와 `HAVING` 아래 줄에 씁니다 |
| `breakConditions`<br>`break-conditions` | `true` | `WHERE`, `HAVING`, `ON`에서 `AND`, `OR`로 이어지는 조건을 짧아도 한 줄에 하나씩 씁니다.<br>끄면 줄 너비를 넘을 때만 나눕니다 |
| `breakGroupBy`<br>`break-group-by` | `false` | `GROUP BY`와 `ORDER BY`의 항목을 항상 키워드 아래에 한 줄에 하나씩 씁니다.<br>끄면 줄 너비를 넘을 때만 나눕니다 |
| `breakSubqueries`<br>`break-subqueries` | `true` | 서브쿼리도 다른 쿼리와 똑같이 줄을 나눕니다.<br>끄면 컬럼과 테이블이 하나씩이고 조건이 하나 이하인 단순한 서브쿼리는 줄 너비 안에서 한 줄로 씁니다 |
| `breakValues`<br>`break-values` | `true` | 행이 하나여도 `VALUES` 아래에 한 줄에 하나씩 씁니다.<br>끄면 줄 너비를 넘을 때만 나눕니다 |

설정을 바꿨을 때의 모양입니다. 누르면 펼쳐집니다.

<details>
<summary><code>breakWith: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakWith: false</code></th></tr>
<tr valign="top">
<td>

```sql
WITH
    a AS (
        SELECT
            1
    ),
    b AS (
        SELECT
            2
    )
SELECT
    *
FROM
    a;
```

</td>
<td>

```sql
WITH a AS (
    SELECT
        1
),
b AS (
    SELECT
        2
)
SELECT
    *
FROM
    a;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakSubqueries: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakSubqueries: false</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a,
    (
        SELECT
            max(x)
        FROM
            u
        WHERE
            u.id = t.id
    ) AS m
FROM
    t
WHERE
    b IN (
        SELECT
            id
        FROM
            v
    );
```

</td>
<td>

```sql
SELECT
    a,
    (SELECT max(x) FROM u WHERE u.id = t.id) AS m
FROM
    t
WHERE
    b IN (SELECT id FROM v);
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakConditions: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakConditions: false</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u ON
        t.a = u.a
        AND t.b = u.b
WHERE
    a = 1
    AND b = 2;
```

</td>
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u ON t.a = u.a AND t.b = u.b
WHERE
    a = 1 AND b = 2;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakOn: true</code></summary>

<table>
<tr><th>기본값</th><th><code>breakOn: true</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u ON t.a = u.a;
```

</td>
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u ON
        t.a = u.a;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>onStyle: leading</code></summary>

<table>
<tr><th>기본값</th><th><code>onStyle: leading</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u ON
        t.a = u.a
        AND t.b = u.b;
```

</td>
<td>

```sql
SELECT
    a
FROM
    t
    JOIN u
        ON t.a = u.a
        AND t.b = u.b;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakValues: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakValues: false</code></th></tr>
<tr valign="top">
<td>

```sql
INSERT INTO t (a, b)
VALUES
    (1, 2);
```

</td>
<td>

```sql
INSERT INTO t (a, b)
VALUES (1, 2);
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakGroupBy: true</code></summary>

<table>
<tr><th>기본값</th><th><code>breakGroupBy: true</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a,
    b
FROM
    t
GROUP BY a, b
ORDER BY a;
```

</td>
<td>

```sql
SELECT
    a,
    b
FROM
    t
GROUP BY
    a,
    b
ORDER BY
    a;
```

</td>
</tr>
</table>

</details>

### 식의 줄바꿈

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;설&#8288;정&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 기본값 | 뜻 |
| --- | --- | --- |
| `breakCase`<br>`break-case` | `true` | 짧아도 `CASE ... END`를 여러 줄로 나눕니다 |
| `breakWhen`<br>`break-when` | `true` | `AND`, `OR`로 이어지는 `WHEN` 조건이 줄 너비를 넘으면 `WHERE`처럼 `WHEN` 아래에 한 줄에 하나씩 씁니다. `FILTER (WHERE ...)`, `MERGE`의 `WHEN`, 함수의 `IF`, `WHILE`, `UNTIL`도 같습니다.<br>끄면 첫 조건을 `WHEN` 뒤에 둡니다 |
| `breakThen`<br>`break-then` | `false` | 짧아도 `CASE` 식의 `THEN`에서 항상 줄을 바꿉니다.<br>끄면 한 줄에 들어가지 않는 `WHEN ... THEN ...`이 있을 때만 나눕니다 |
| `breakAllThen`<br>`break-all-then` | `true` | `CASE` 식에서 `THEN`을 다음 줄에 써야 하는 `WHEN ... THEN ...`이 하나라도 있으면 모든 `THEN`에서 줄을 바꿉니다.<br>끄면 들어가지 않는 것만 나눕니다. 안쪽에 있는 다른 `CASE`는 따로 판단합니다 |
| `breakClosingThen`<br>`break-closing-then` | `false` | 조건이 여러 줄이고 `)`로 시작하는 줄에서 끝날 때도 `THEN`에서 줄을 바꿉니다.<br>끄면 `) THEN 값`으로 이어 쓰고 이 때문에 다른 `THEN`까지 다음 줄로 내리지는 않습니다 |
| `thenStyle`<br>`then-style` | `indented` | 한 줄에 들어가지 않는 `CASE` 식에서 `THEN`을 둘 위치입니다.<br>`indented`는 다음 줄에서 `WHEN`보다 한 단계 안쪽, `aligned`는 다음 줄에서 `WHEN`과 같은 위치입니다. 둘 다 값은 `THEN` 뒤에 붙입니다.<br>`trailing`은 `IF` 문처럼 `THEN`을 조건 끝에 두고 값을 다음 줄에 들여 씁니다 |
| `breakParentheses`<br>`break-parentheses` | `true` | 괄호로 묶은 `AND`, `OR` 조건이 줄 너비를 넘으면 괄호 안을 한 단계 들여 쓰고 조건을 한 줄에 하나씩 둡니다.<br>끄면 첫 조건을 여는 괄호 뒤에, 닫는 괄호를 마지막 조건 뒤에 둡니다 |
| `breakLists`<br>`break-lists` | `true` | `IN (...)`, `ARRAY[...]` 같은 값 목록이 줄 너비를 넘으면 한 줄에 하나씩 씁니다.<br>끄면 한 줄에 들어가는 만큼 채웁니다 |
| `breakArguments`<br>`break-arguments` | `false` | 함수 호출이 줄 너비를 넘으면 곧바로 인자를 한 줄에 하나씩 나눕니다. `OVER (...)`는 절을 한 줄에 하나씩 나눕니다.<br>끄면 먼저 괄호 안의 내용을 모두 한 줄에 모아 봅니다 |
| `breakAlias`<br>`break-alias` | `true` | 별칭이 줄 너비를 넘거나 앞의 식이 연산자에서 여러 줄로 나뉘면 `AS`를 다음 줄에 씁니다.<br>끄면 별칭은 항상 식 뒤에 두고 넘치면 앞의 식을 나눕니다 |
| `breakOperators`<br>`break-operators` | `true` | `+`, `-`, `\|\|`로 이어지는 계산식이 줄 너비를 넘으면 연산자마다 줄을 바꿉니다. `*`, `/`로 묶인 부분은 그것만으로 넘칠 때만 나눕니다.<br>끄면 한 줄에 들어가는 만큼 채웁니다 |

설정을 바꿨을 때의 모양입니다. 누르면 펼쳐집니다.

<details>
<summary><code>breakWhen: false</code></summary>

```sql
-- 기본값
SELECT
    CASE
        WHEN
            order_status = 'shipped'
            AND delivered_at IS NOT NULL
            AND delivered_at < CURRENT_DATE
            THEN 'done'
        WHEN order_status = 'new'
            THEN 'open'
    END AS state
FROM
    orders;

-- breakWhen: false
SELECT
    CASE
        WHEN order_status = 'shipped'
            AND delivered_at IS NOT NULL
            AND delivered_at < CURRENT_DATE
            THEN 'done'
        WHEN order_status = 'new'
            THEN 'open'
    END AS state
FROM
    orders;
```

</details>

<details>
<summary><code>breakThen: true</code></summary>

<table>
<tr><th>기본값</th><th><code>breakThen: true</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    CASE
        WHEN order_status = 'new' THEN 'open'
        WHEN order_status = 'done' THEN 'closed'
    END AS state
FROM
    orders;
```

</td>
<td>

```sql
SELECT
    CASE
        WHEN order_status = 'new'
            THEN 'open'
        WHEN order_status = 'done'
            THEN 'closed'
    END AS state
FROM
    orders;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakAllThen: false</code></summary>

```sql
-- 기본값
SELECT
    CASE
        WHEN phone IS NULL
            THEN 'none'
        WHEN regexp_like(phone, '^01[016789]-[0-9]{3,4}-[0-9]{4}$')
            THEN regexp_replace(phone, '-[0-9]{3,4}-', '-****-')
        WHEN refund_amount > 0
            THEN 'refund'
        ELSE phone
    END AS p
FROM
    customers;

-- breakAllThen: false
SELECT
    CASE
        WHEN phone IS NULL THEN 'none'
        WHEN regexp_like(phone, '^01[016789]-[0-9]{3,4}-[0-9]{4}$')
            THEN regexp_replace(phone, '-[0-9]{3,4}-', '-****-')
        WHEN refund_amount > 0 THEN 'refund'
        ELSE phone
    END AS p
FROM
    customers;
```

</details>

<details>
<summary><code>breakClosingThen: true</code></summary>

<table>
<tr><th>기본값</th><th><code>breakClosingThen: true</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    CASE
        WHEN status = 'new' THEN 'open'
        WHEN status IN (
            'canceled_by_customer',
            'canceled_by_store',
            'canceled_by_admin'
        ) THEN 'canceled'
    END AS state
FROM
    orders;
```

</td>
<td>

```sql
SELECT
    CASE
        WHEN status = 'new'
            THEN 'open'
        WHEN status IN (
            'canceled_by_customer',
            'canceled_by_store',
            'canceled_by_admin'
        )
            THEN 'canceled'
    END AS state
FROM
    orders;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>thenStyle: aligned</code>, <code>thenStyle: trailing</code></summary>

```sql
-- 기본값
SELECT
    CASE
        WHEN regexp_like(phone, '^01[016789]')
            THEN regexp_replace(phone, '-[0-9]{3,4}-', '-****-')
        ELSE phone
    END AS masked_phone
FROM
    customers;

-- thenStyle: aligned
SELECT
    CASE
        WHEN regexp_like(phone, '^01[016789]')
        THEN regexp_replace(phone, '-[0-9]{3,4}-', '-****-')
        ELSE phone
    END AS masked_phone
FROM
    customers;

-- thenStyle: trailing
SELECT
    CASE
        WHEN regexp_like(phone, '^01[016789]') THEN
            regexp_replace(phone, '-[0-9]{3,4}-', '-****-')
        ELSE
            phone
    END AS masked_phone
FROM
    customers;
```

</details>

<details>
<summary><code>breakParentheses: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakParentheses: false</code></th></tr>
<tr valign="top">
<td>

```sql
SELECT
    a
FROM
    orders
WHERE
    order_status = 'open'
    AND (
        customer_name LIKE 'kim%'
        OR customer_name LIKE 'lee%'
        OR customer_name LIKE 'park%'
    );
```

</td>
<td>

```sql
SELECT
    a
FROM
    orders
WHERE
    order_status = 'open'
    AND (customer_name LIKE 'kim%'
        OR customer_name LIKE 'lee%'
        OR customer_name LIKE 'park%');
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakOperators: false</code></summary>

```sql
-- 기본값
SELECT
    product_amount
        + delivery_fee
        + packaging_fee
        - coupon_discount
        - point_discount
        AS pay
FROM
    orders;

-- breakOperators: false
SELECT
    product_amount + delivery_fee + packaging_fee - coupon_discount
        - point_discount
        AS pay
FROM
    orders;
```

</details>

<details>
<summary><code>breakArguments: true</code></summary>

```sql
-- 기본값
SELECT
    max_by(
        orders_archive.customer_full_name, orders_archive.created_at_timestamp
    ) AS last_customer
FROM
    t;

-- breakArguments: true
SELECT
    max_by(
        orders_archive.customer_full_name,
        orders_archive.created_at_timestamp
    ) AS last_customer
FROM
    t;
```

</details>

<details>
<summary><code>breakAlias: false</code></summary>

```sql
-- 기본값
SELECT
    max_by(orders.customer_name, orders.created_at)
        AS name_of_the_customer_of_the_last_order
FROM
    t;

-- breakAlias: false
SELECT
    max_by(
        orders.customer_name, orders.created_at
    ) AS name_of_the_customer_of_the_last_order
FROM
    t;
```

</details>

### 긴 함수 호출과 조건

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

`CASE` 식은 다음 순서로 나눕니다.

1. `WHEN ... THEN ...`이 한 줄에 들어가면 한 줄로 씁니다.

2. 하나라도 들어가지 않으면 그 `CASE`의 모든 `THEN` 앞에서 나누고 `THEN`을 `WHEN`보다 한 단계 안쪽에 씁니다. 값은 항상 `THEN`과 `ELSE` 뒤에 붙입니다.

3. 그래도 넘치는 부분만 괄호 안을 나눕니다. `AND`, `OR`로 이어지는 조건은 `WHEN` 아래에 한 줄에 하나씩 씁니다.

4. 조건이 `)`로 시작하는 줄에서 끝나면 `) THEN 값`으로 이어 씁니다. 이런 조건은 2번에서 한 줄에 들어가지 않는 것으로 치지 않습니다.

```sql
SELECT
    CASE
        WHEN regexp_like(phone_number, '^01[016789]-[0-9]{3,4}-[0-9]{4}$')
            THEN regexp_replace(phone_number, '-[0-9]{3,4}-', '-****-')
        WHEN regexp_like(
            phone_number, '^(02|0[3-6][1-5])-[0-9]{3,4}-[0-9]{4}(-[0-9]{1,4})?$'
        ) THEN 'office'
        WHEN
            phone_number IS NULL
            AND home_phone_number IS NOT NULL
            AND country_code = 'KR'
            THEN 'home'
        ELSE 'unknown'
    END AS masked_phone_number
FROM
    customers;
```

함수 본문의 `IF`, `CASE` 문과 `MERGE`의 `WHEN`은 뒤에 값이 아니라 문장이 오므로 `THEN` 뒤에서 줄을 바꾸고 문장을 다음 줄에 씁니다.

### DDL, DML, 함수의 줄바꿈

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;설&#8288;정&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | 기본값 | 뜻 |
| --- | --- | --- |
| `breakSet`<br>`break-set` | `true` | `SET`, `WITH SESSION`, `WINDOW`, `MEASURES`, `SUBSET`, `DEFINE`의 항목이 하나여도 키워드 아래 줄에 씁니다 |
| `breakColumns`<br>`break-columns` | `true` | `CREATE TABLE`의 컬럼 정의를 한 줄에 하나씩 씁니다.<br>끄면 줄 너비를 넘을 때만 나눕니다 |
| `breakProperties`<br>`break-properties` | `true` | `WITH (...)` 속성이 하나여도 한 줄에 하나씩 씁니다.<br>끄면 줄 너비를 넘을 때만 나눕니다 |
| `breakTableFunctions`<br>`break-table-functions` | `true` | `MATCH_RECOGNIZE`, `PIVOT`, `JSON_TABLE`, `NEAREST`의 괄호 안을 짧아도 여러 줄로 나눕니다 |
| `breakFunctions`<br>`break-functions` | `true` | 함수의 `RETURNS`, 속성, 구현부를 각각 다른 줄에 씁니다.<br>끄면 구현부가 `RETURN` 하나인 짧은 함수는 한 줄로 씁니다 |
| `breakMerge`<br>`break-merge` | `true` | `MERGE`의 `DELETE`를 `UPDATE`, `INSERT`처럼 항상 `THEN` 아래 줄에 씁니다.<br>끄면 한 줄에 들어가는 `THEN DELETE`는 한 줄에 둡니다 |
| `breakReturn`<br>`break-return` | `true` | 함수의 `RETURN` 값이 한 줄에 들어가지 않으면 `RETURN` 아래 줄에 들여 씁니다.<br>끄면 값을 `RETURN` 뒤에서 시작하고 괄호 안을 나눕니다 |
| `indentFunctions`<br>`indent-functions` | `true` | 함수의 `RETURNS`, 속성, 구현부를 `FUNCTION`보다 한 단계 들여 씁니다 |

설정을 바꿨을 때의 모양입니다. 누르면 펼쳐집니다.

<details>
<summary><code>breakFunctions: false</code></summary>

```sql
-- 기본값
CREATE FUNCTION f(x INTEGER)
    RETURNS INTEGER
    RETURN x + 1;

-- breakFunctions: false
CREATE FUNCTION f(x INTEGER) RETURNS INTEGER RETURN x + 1;
```

</details>

<details>
<summary><code>breakMerge: false</code></summary>

<table>
<tr><th>기본값</th><th><code>breakMerge: false</code></th></tr>
<tr valign="top">
<td>

```sql
MERGE INTO t
USING u ON t.a = u.a
WHEN MATCHED THEN
    DELETE;
```

</td>
<td>

```sql
MERGE INTO t
USING u ON t.a = u.a
WHEN MATCHED THEN DELETE;
```

</td>
</tr>
</table>

</details>

<details>
<summary><code>breakReturn: false</code></summary>

```sql
-- 기본값
CREATE FUNCTION mask(phone VARCHAR)
    RETURNS VARCHAR
    RETURN
        regexp_replace(phone, '([0-9]{3})-[0-9]{3,4}-([0-9]{4})', '$1-****-$2');

-- breakReturn: false
CREATE FUNCTION mask(phone VARCHAR)
    RETURNS VARCHAR
    RETURN regexp_replace(
        phone, '([0-9]{3})-[0-9]{3,4}-([0-9]{4})', '$1-****-$2'
    );
```

</details>

<details>
<summary><code>indentFunctions: false</code></summary>

<table>
<tr><th>기본값</th><th><code>indentFunctions: false</code></th></tr>
<tr valign="top">
<td>

```sql
CREATE FUNCTION f(x INTEGER)
    RETURNS INTEGER
    RETURN x + 1;
```

</td>
<td>

```sql
CREATE FUNCTION f(x INTEGER)
RETURNS INTEGER
RETURN x + 1;
```

</td>
</tr>
</table>

</details>

### 편집기

VS Code에만 있는 설정입니다.

| 설정 | 기본값 | 뜻 |
| --- | --- | --- |
| `showProblems` | `true` | Trino 문법에 맞지 않아 포맷하지 않은 문장을 편집기에 표시합니다 |

## 개발

| 경로 | 내용 |
| --- | --- |
| `crates/core` | 토크나이저, 파서, 출력기 (외부 의존성 없음) |
| `crates/cli` | 명령줄 프로그램 |
| `crates/wasm` | VS Code 확장, 웹 페이지, DBeaver 플러그인에 들어가는 WebAssembly |
| `vscode` | VS Code 확장 |
| `web` | 웹 페이지. `vscode`의 설정과 WebAssembly를 HTML 파일 하나에 넣습니다 |
| `dbeaver` | DBeaver 플러그인. 빌드할 때 [Chicory](https://chicory.dev)가 WebAssembly를 Java 바이트코드로 바꿉니다 |
| `tools/verify` | Trino 공식 파서를 이용한 검증 |

```sh
cargo test                               # UPDATE=1을 주면 testdata의 기대 결과를 다시 씁니다
cargo build --release -p renkov-cli
(cd vscode && npm install && npm run package && npm test)
(cd vscode && npm run web)                # web/dist/renkov.html
cargo build --profile jar --target wasm32-unknown-unknown -p renkov-wasm
mvn -f dbeaver/pom.xml package && python3 dbeaver/package.py   # JDK 11 이상
```

[릴리즈 페이지](https://github.com/anarchy54/renkov/releases/new)에서 `v0.2.0` 같은 새 태그로 릴리즈를 게시하거나 그런 태그를 푸시하면 GitHub Actions가 VS Code 확장, DBeaver 플러그인, Windows 실행 파일을 빌드하고 테스트한 뒤 릴리즈에 올립니다. 이어서 `tools/pages.sh`로 `gh-pages` 브랜치에 웹 페이지와 DBeaver 플러그인을 올려 https://anarchy54.github.io/renkov/ 을 새 버전으로 바꿉니다. 이 브랜치는 직접 고치지 않습니다.

### Trino 공식 파서로 검증하기

Trino 문법에 따라 무작위로 만든 SQL에 주석, `-- renkov:` 주석, 템플릿을 섞고 설정을 바꿔 가며 포맷한 뒤 다음을 확인합니다. 코드를 바꿀 때마다 GitHub Actions에서도 돕니다. JDK 25, Maven, Python 3이 필요합니다.

- 포맷 전후의 구문 트리가 같은지. `{% if %}`는 조건이 참일 때와 거짓일 때를 모두 봅니다.
- 두 번 포맷해도 결과가 같은지
- 괄호와 템플릿 태그의 위치, 줄 너비, 빈 줄, 줄 끝 공백 같은 모양이 맞는지

```sh
tools/verify/random.sh        # 다른 SQL로 돌리려면 tools/verify/random.sh 4 5 6
```

`tools/verify/run.sh`는 Trino 저장소의 문서와 테스트에서 SQL을 모으고 포맷 전후의 구문 트리가 같은지 Trino 공식 파서로 확인합니다.

```sh
tools/verify/run.sh path/to/trino
```

새 Trino 버전의 키워드는 `python3 tools/gen_keywords.py path/to/SqlBase.g4 > crates/core/src/keywords.rs`로 반영합니다.

## 라이선스

[MIT](LICENSE) 라이선스입니다. 함께 배포하는 Chicory, Rust 표준 라이브러리와 Trino 문법에서 뽑은 키워드 목록의 라이선스는 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)에 있습니다. 실행 파일에서는 `renkov --licenses`로 모두 볼 수 있습니다.

Trino의 공식 프로젝트가 아닙니다.
