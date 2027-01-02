# 변경 기록

## 0.8.0 (2027-01-02)

문법에 맞는 SQL의 포맷 결과는 0.7.8과 같습니다.

### 추가
- 문법 오류로 포맷하지 못한 문장 바로 위에 오류의 위치와 내용을 주석으로 넣습니다. (`addErrorComments`, 기본값 켜짐)
  - 다시 포맷하면 새 내용으로 바뀌고 오류를 고치면 사라집니다.
  - 전에는 DBeaver에서 문장이 포맷되지 않아도 아무 안내가 없었습니다. VS Code의 밑줄 경고는 그대로입니다.
  - Jinja 템플릿이 있는 파일(dbt)에는 넣지 않습니다.

### 변경
- 한국어 VS Code에서는 포맷하지 않은 문장의 안내가 "포맷하지 않음:"으로 시작합니다. 문법 오류의 내용은 전처럼 영어로 나옵니다.
- DBeaver 설정 화면의 "쉼표 위치"를 VS Code와 같은 "콤마 위치"로 바꿨습니다.
- DBeaver 설치 페이지에 아이콘과 설명을 넣고 한국어 DBeaver의 메뉴 이름을 함께 적었습니다.
- VS Code의 영어 설정 설명에서 어색한 표현을 고쳤습니다.
- README, 변경 기록, Marketplace 설명, VS Code 설정 설명과 설치 페이지의 한글 문장을 다듬었습니다.

### 수정
- README와 Marketplace 설명이 공백과 줄바꿈 정리도 설정에서 끌 수 있는 것처럼 읽히던 것을 바로잡았습니다.
- 휴대폰에서 DBeaver 설치 페이지의 주소가 잘리던 문제를 고쳤습니다.

### 예시
```sql
-- 전
select a from ;

-- 후
-- [renkov error] 2:15 unexpected ';', expected name
select a from ;
```

### 검증
- 전체 자동 테스트를 통과했습니다.
- 설치 페이지를 1100px 너비의 밝은 화면과 360px 너비의 어두운 화면에서 확인했습니다.

## 0.7.8 (2026-12-31)

### 수정
- SQL 맨 뒤에 들여 쓴 주석의 들여쓰기가 사라지던 문제를 고쳤습니다. `;`를 자동으로 붙일 때와 원래 `;`가 있을 때 생겼습니다.
  - 위에 빈 줄이 있는 주석도 들여쓰기를 유지합니다. 0.7.7에서는 왼쪽 끝으로 옮겼습니다.
  - 주석 다음 줄에 `;`가 있으면 주석과 `;`를 각각 제 줄에 둡니다. 전에는 `tbl; -- comment`처럼 한 줄로 합쳤습니다.
- 왼쪽 끝에 쓴 주석은 전처럼 왼쪽 끝에 둡니다.

### 예시
```sql
-- 전
FROM
    tbl;
-- comment

-- 후
FROM
    tbl;
    -- comment
```

### 검증
- 맨 뒤 주석의 들여쓰기가 남는지를 코드를 바꿀 때마다 도는 무작위 검사에 추가했습니다.

## 0.7.7 (2026-12-30)

### 수정
- SQL 맨 뒤의 주석 위에 있던 빈 줄이 지워지던 문제를 고쳤습니다.
  - 끝에 `;`를 붙이지 않는 설정(DBeaver의 기본값)에서 들여 쓴 주석이 있을 때 생겼습니다. 이제 빈 줄 아래의 주석은 앞의 절과 떼어 놓고 왼쪽 끝에 씁니다.
  - 주석 다음 줄에 `;`가 있을 때도 빈 줄을 남깁니다.

### 예시
```sql
-- 전
WHERE
    a = 1
    -- 메모

-- 후
WHERE
    a = 1

-- 메모
```

### 검증
- 맨 뒤 주석 위의 빈 줄이 남는지를 코드를 바꿀 때마다 도는 무작위 검사에 추가했습니다.

## 0.7.6 (2026-12-30)

### 변경
- VS Code 확장의 아이콘을 바꿨습니다.

### 수정
- 0.7.5에서 `/* renkov: ignore-start */` 뒤 같은 줄에 SQL이 있으면 주석의 마지막 `/`가 지워지던 문제를 고쳤습니다. 이 형태를 쓴다면 꼭 업데이트하세요.
- `a || b IN (SELECT ...)`가 `||` 앞에서 나뉠 때 서브쿼리와 닫는 괄호의 들여쓰기를 맞췄습니다. 이어진 줄에서 열리는 다른 괄호도 같습니다.
- `fullTypeNames`를 껐을 때 긴 `ARRAY<ROW(...)>`, `MAP<...>`의 들여쓰기를 맞췄습니다.
- `GRANT`, `REVOKE`의 역할 목록이 `lineWidth`를 넘으면 줄을 나눕니다.
- `MERGE INTO 테이블 AS 별칭`이 `lineWidth`를 넘으면 별칭을 다음 줄에 씁니다.
- 테이블 함수의 `COPARTITION`에 긴 목록이 여러 개일 때 들여쓰기를 맞췄습니다.

### 예시
```sql
-- 전
WHERE
    first_very_long_column_name_here
        || another_long_column_name_that_is_long
        || x IN (
        SELECT
            b
        FROM
            u
    )

-- 후
WHERE
    first_very_long_column_name_here
        || another_long_column_name_that_is_long
        || x IN (
            SELECT
                b
            FROM
                u
        )
```

### 검증
- 코드를 바꿀 때마다 무작위 SQL을 포맷해 Trino 파서로 전후를 비교하고 두 번 포맷한 결과와 모양을 확인하는 검사를 GitHub Actions에 넣었습니다. 주석, 템플릿, 설정 조합도 섞습니다.
- 이 검사는 0.7.3의 템플릿 버그와 0.7.5에서 고친 태그 들여쓰기 버그를 찾아냅니다.

## 0.7.5 (2026-12-30)

### 수정
- 템플릿 태그의 들여쓰기
  - `{% endif %}`, `{% else %}`, `{% elif %}`가 여는 `{% if %}`와 같은 위치에 옵니다. 전에는 목록이나 절의 끝에 있는 `{% endif %}`가 한 단계 왼쪽으로 나왔습니다. `{% for %}` 같은 다른 태그도 같습니다.
  - 여는 태그를 들여 써도 앞 절이 아니라 뒤에 오는 절에 맞춥니다.
- 파일이 `{% endif %} {% endfor %}`처럼 한 줄에 있는 태그로 끝날 때 줄 끝에 공백이 남던 문제를 고쳤습니다.

### 예시
```sql
-- 전
SELECT
    o.id
    {% if with_name %}
    , c.name
{% endif %}
FROM
    orders AS o

-- 후
SELECT
    o.id
    {% if with_name %}
    , c.name
    {% endif %}
FROM
    orders AS o
```

### 검증
- 태그를 무작위로 넣은 SQL 2만 4천 개에서 여는 태그와 닫는 태그의 위치가 맞고 두 번 포맷해도 결과가 같습니다.
- `{% if %}`, `{% else %}`를 넣은 SQL 1,320개를 조건이 참일 때와 거짓일 때로 각각 펼쳐 Trino 파서로 비교했고 의미가 모두 같습니다.
- 태그가 없는 SQL의 결과는 0.7.4와 같습니다.

## 0.7.4 (2026-12-30)

### 수정
- 템플릿이 있는 SQL
  - 함수나 타입 자리에 있는 `{{ MyMacro }}(a)`, `CAST(b AS ${Type})`의 대소문자를 바꾸지 않습니다.
  - `{% else %}` 같은 태그 바로 뒤의 이름을 별칭으로 보고 `AS`를 넣던 문제를 고쳤습니다.
  - 콤마가 `{% if %}`, `{% endif %}`를 넘어 옮겨지던 문제를 고쳤습니다. 이제 포맷 전후에 태그의 위치도 비교하고 다르면 원본을 그대로 둡니다.
- `JOIN u -- 설명`의 주석이 `ON` 조건 뒤로 밀리지 않습니다. 조건은 `ON` 아래 줄에 씁니다.
- `commaStyle`이 `leading`일 때 컬럼 위에 주석이 있으면 콤마만 한 줄에 남던 문제를 고쳤습니다.
- `;` 없는 문장 뒤에 들여 쓴 주석이 있을 때 두 번째 포맷에서 빈 줄이 생기던 문제를 고쳤습니다.
- `EXISTS ((SELECT ...))`처럼 괄호가 두 겹인 서브쿼리도 포맷합니다.
- 웹용 VS Code에서 확장을 불러올 수 있게 파일 하나로 묶었습니다.
- `renkov-dbeaver.jar`를 직접 실행할 때 입력이 UTF-8이 아니면 시스템 인코딩(한국어 Windows는 MS949)으로 읽고 씁니다. 전에는 한글이 깨졌습니다.
- `renkov.properties`에 `C:\users`처럼 잘못된 `\u`가 있으면 포맷과 설정 화면이 동작하지 않던 문제를 고쳤습니다. 이제 그 줄만 무시합니다.
- DBeaver 설정 화면에서 바꾼 값이 취소해도 저장되던 문제를 고쳤습니다. 미리보기에는 바로 반영되고 **Apply** 나 **Apply and Close** 를 눌러야 저장됩니다.

### 예시
```sql
-- 전
select o.id
{% if with_name %}
, c.name
{% endif %}
from orders o
join customers c -- 고객
  on o.cid = c.id -- 키

-- 후
SELECT
    o.id
    {% if with_name %}
    , c.name
{% endif %}
FROM
    orders AS o
    JOIN customers AS c ON -- 고객
        o.cid = c.id -- 키
```

### 검증
- Trino 문법으로 만든 SQL 2만 2천 개를 포맷하고 Trino 파서로 전후를 비교했습니다. 주석과 옵션을 무작위로 섞은 묶음은 두 번 포맷해도 결과가 같습니다.
- `{% if %}`, `{% else %}`를 넣은 SQL 1,320개를 조건이 참일 때와 거짓일 때로 각각 펼쳐서 비교했습니다. 0.7.3에서는 2,640번 중 375번 달라졌고 이제 모두 같습니다.
- 웹용 VS Code는 파일 구성만 확인했고 실제 사이트에서는 확인하지 못했습니다.

## 0.7.3 (2026-12-30)

### 추가
- 소스 코드를 MIT 라이선스로 공개했습니다.
- DBeaver에서 `https://anarchy54.github.io/renkov/` 주소로 설치하고 업데이트할 수 있습니다. **Help > Install New Software... > Add...** 의 Location에 넣습니다. zip으로 설치했다면 이 주소를 한 번 추가하면 됩니다.
- 모든 배포 파일에 라이선스와 외부 라이브러리 고지를 넣었습니다. `renkov.exe`는 `--licenses`로 보여 줍니다.
- 지금까지의 릴리즈 노트를 `CHANGELOG.md`에 모았습니다.

### 변경
- README와 VS Code Marketplace 설명에 영어 소개를 넣었습니다.

### 수정
- 주석이 특이한 위치에 있으면 두 번 포맷할 때 줄바꿈이 달라지던 문제를 고쳤습니다.

### 예시
`breakParentheses`를 끄고 다음 SQL을 포맷하면 전에는 한 번 더 포맷할 때 `-- 둘째`의 들여쓰기가 달라졌습니다. 이제 처음부터 같습니다.

```sql
-- 전
select ((b = 1 or -- 첫째
not g
-- 둘째
)) x from t;

-- 후
SELECT
    (
        (b = 1 OR NOT g) -- 첫째
        -- 둘째
    ) AS x
FROM
    t;
```

### 검증
- SQL 묶음 6개(묶음마다 약 3,000개)를 8가지 옵션 조합으로 포맷하고 Trino 파서로 비교했습니다. 의미가 달라진 것이 없고 두 번 포맷해도 결과가 모두 같습니다.

## 0.7.2 (2026-12-30)

### 추가
- `-- renkov: wrap N`, `wrap fill`, `wrap keep` 주석을 `AND`, `OR` 조건에도 쓸 수 있습니다. `WHERE`, `HAVING`, `ON`, `WHEN`, `FILTER`, 함수의 `IF`, 괄호 안의 조건에서 첫 조건 바로 위 줄에 답니다.
- 새 옵션 3개
  - `breakAllThen` (기본값 `true`): `CASE`에서 `THEN` 하나를 다음 줄에 써야 하면 모든 `THEN`에서 줄을 바꿉니다.
  - `breakClosingThen` (기본값 `false`): 켜면 `)` 뒤의 `THEN`도 다음 줄에 씁니다.
  - `breakOperators` (기본값 `true`): 줄 너비를 넘는 계산식을 `+`, `-`, `||`마다 나눕니다.

### 변경
- 한 `CASE` 안에서 `THEN`의 위치를 맞춥니다. 하나라도 다음 줄에 써야 하면 모두 다음 줄에 씁니다.
- 여러 줄로 나뉜 조건이 `)`로 시작하는 줄에서 끝나면 `) THEN 값`으로 이어 씁니다. 이것 때문에 다른 `THEN`을 내리지는 않습니다.
- 긴 계산식은 줄을 채우지 않고 한 줄에 하나씩 씁니다. `*`, `/`로 묶인 부분은 그것만으로 넘칠 때만 나눕니다.
- `ON`의 조건을 `WHERE`처럼 아래 줄에 씁니다. `onStyle`의 기본값이 `trailing`으로 돌아왔습니다. 조건 전체가 괄호로 묶여 있고 길면 `ON (`에서 줄을 끝냅니다.

### 제거
- `addParentheses` 옵션을 없앴습니다. 이제 `AND`와 `OR`가 섞여 있어도 괄호를 넣지 않습니다.
  - VS Code 설정이나 DBeaver의 `renkov.properties`에 남아 있어도 포맷은 그대로 동작합니다.
  - `renkov.exe`에 `--add-parentheses`를 직접 적었다면 오류가 나므로 지워 주세요.

### 예시
`) THEN`, `AND` 조건, 짧은 조건이 섞인 `CASE`

```sql
SELECT
    CASE
        WHEN status = 'new'
            THEN 'open'
        WHEN status IN (
            'canceled_by_customer',
            'canceled_by_store',
            'canceled_by_admin'
        ) THEN 'canceled'
        WHEN
            status = 'refund'
            AND refund_amount > 0
            AND refunded_at IS NOT NULL
            AND region = 'KR'
            THEN 'refund'
        ELSE status
    END AS state
FROM
    orders;
```

긴 조건을 괄호로 묶은 경우

```sql
SELECT
    CASE
        WHEN status = 'new' THEN 'open'
        WHEN (
            status = 'canceled'
            AND refund_amount > 0
            AND canceled_at IS NOT NULL
            AND region = 'KR'
        ) THEN 'refund'
        ELSE status
    END AS state
FROM
    orders;
```

계산식, `ON`, `wrap` 주석

```sql
SELECT
    product_amount
        + delivery_fee
        + packaging_fee
        - coupon_discount
        - point_discount
        AS pay
FROM
    orders AS o
    JOIN customers AS c ON
        o.customer_id = c.id
        AND o.region = c.region
    JOIN stores AS s ON (
        o.store_id = s.id
        AND o.region = s.region
        AND s.closed_at IS NULL
        AND s.deleted_at IS NULL
    )
    JOIN products AS p ON o.product_id = p.id
WHERE
    -- renkov: wrap 2
    created_at >= DATE '2026-01-01' AND created_at < DATE '2026-02-01'
    AND amount >= 1000              AND amount < 50000;
```

### 검증
- SQL 묶음 6개(묶음마다 약 3,000개)를 8가지 옵션 조합으로 포맷하고 Trino 파서로 비교했습니다. 의미가 달라진 것은 없습니다.
- 주석과 `wrap`, `ignore`를 무작위로 넣은 테스트를 통과했습니다.
- DBeaver 26.3.1(Linux)에서 설정 화면을 확인했습니다. Windows의 DBeaver에서는 확인하지 않았습니다.
- 알려진 문제: 무작위로 만든 SQL 2개는 일부 옵션 조합에서 두 번 포맷하면 줄바꿈이 달라집니다. 의미는 같습니다.

## 0.7.1 (2026-12-29)

### 변경

- 한 줄에 들어가지 않는 `CASE` 식은 `THEN` 앞에서 나누고 `THEN`을 `WHEN`보다 한 단계 안쪽에 씁니다. 값은 항상 `THEN`과 `ELSE` 뒤에 붙입니다. `WHEN`의 괄호나 조건이 여러 줄이 되어도 `THEN`의 위치는 같습니다.
- `thenStyle`의 값이 바뀌었습니다. `leading`은 없어졌습니다.
  - `indented`(기본값): 다음 줄에 `WHEN`보다 한 단계 안쪽
  - `aligned`: 다음 줄에 `WHEN`과 같은 위치
  - `trailing`: 조건 끝에 두고 값을 다음 줄에 씁니다. v0.7.0의 모양입니다.
- 여러 줄로 나뉘는 `JOIN`과 `MERGE`의 조건은 `ON` 앞에서 나눕니다. `onStyle`의 기본값이 `leading`으로 바뀌었고 `trailing`으로 바꾸면 v0.7.0의 모양이 됩니다.
- `breakThen`을 켜면 짧아도 `THEN`에서 항상 줄을 바꿉니다. `ELSE`에는 더 이상 적용되지 않습니다.

함수 본문의 `IF`, `CASE` 문과 `MERGE`의 `WHEN ... THEN`은 뒤에 문장이 오므로 그대로입니다.

### 예시

```sql
SELECT
    o.id,
    CASE
        WHEN o.phone IS NULL THEN 'none'
        WHEN regexp_like(o.phone, '^01[016789]-[0-9]{3,4}-[0-9]{4}$')
            THEN regexp_replace(o.phone, '-[0-9]{3,4}-', '-****-')
        WHEN regexp_like(
            o.phone, '^(02|0[3-6][1-5])-[0-9]{3,4}-[0-9]{4}(-[0-9]{1,4})?$'
        )
            THEN 'office'
        WHEN
            o.status = 'canceled'
            AND o.canceled_at IS NOT NULL
            AND o.refund_amount > 0
            THEN 'refund'
        ELSE o.phone
    END AS masked_phone
FROM
    orders AS o
    JOIN customers AS c
        ON o.customer_id = c.id
        AND o.region = c.region
    JOIN regions AS r ON r.id = c.region_id;
```

### 검증

- Trino 문서와 테스트에서 모은 SQL 2,919개와 임의로 만든 조건 3,000개를 옵션 조합 8가지로 포맷하고 의미가 그대로인지 Trino 공식 파서로 확인했습니다.
- VS Code 확장과 DBeaver 플러그인의 자동 테스트를 통과했습니다.

## 0.7.0 (2026-12-29)

### 추가
- 나누는 위치를 고르는 옵션을 추가했습니다: `thenStyle`, `onStyle`, `breakReturn`, `breakMerge`

### 변경
포맷 전체를 네 가지 규칙으로 통일했습니다. 이미 포맷한 파일도 다시 포맷하면 줄이 달라질 수 있습니다.

- 한 줄에 들어가지 않는 `CASE`는 `IF` 문처럼 `THEN`과 `ELSE`에서 줄을 끝내고 값을 다음 줄에 들여 씁니다. `breakThen`의 뜻도 여기에 맞게 바뀌었습니다.
- `JOIN`과 `MERGE`의 `ON`도 `WHERE`처럼 조건을 모두 아래 줄에 씁니다.
- 함수의 `RETURN` 값이 길면 `RETURN` 아래 줄에 씁니다.
- `VALUES`의 행은 하나뿐이어도 항상 아래 줄에 씁니다. 괄호 안의 `VALUES`도 같습니다.
- `MERGE`의 `DELETE`를 `UPDATE`, `INSERT`처럼 `THEN` 다음 줄에 씁니다.
- 연산자에서 여러 줄로 나뉜 식의 별칭은 `AS`부터 새 줄에 씁니다.
- 긴 `ALTER TABLE`, `COMMENT ON`, `SET SESSION`도 줄 너비에 맞춰 나눕니다.

### 수정
- 컬럼 정의가 길 때 `DECIMAL(38, 0)` 같은 타입이 여러 줄로 쪼개지던 문제를 고쳤습니다. 이제 `COMMENT`를 다음 줄로 내립니다.

### 예시
```sql
SELECT
    o.id,
    o.status = 'paid'
        AND o.amount > 10000
        AND c.last_purchase_at >= DATE '2026-01-01'
        AS is_vip,
    CASE
        WHEN o.phone IS NULL THEN 'none'
        WHEN regexp_like(o.phone, '^01[016789]-[0-9]{3,4}-[0-9]{4}$') THEN
            regexp_replace(o.phone, '-[0-9]{3,4}-', '-****-')
        WHEN
            o.status = 'canceled'
            AND o.canceled_at IS NOT NULL
            AND o.refund_amount > 0
        THEN
            'refund'
        ELSE o.phone
    END AS phone
FROM
    orders AS o
    JOIN customers AS c ON
        o.customer_id = c.id
        AND o.region = c.region;

CREATE TABLE daily_sales (
    amount DECIMAL(38, 0) NOT NULL
        COMMENT '하루 동안 결제된 금액의 합계이며 취소된 금액은 빼고 계산합니다',
    sold_on DATE
);

MERGE INTO t
USING u ON t.id = u.id
WHEN MATCHED AND u.deleted THEN
    DELETE
WHEN NOT MATCHED THEN
    INSERT (id)
    VALUES
        (u.id);

CREATE FUNCTION mask(phone VARCHAR)
    RETURNS VARCHAR
    RETURN
        regexp_replace(phone, '([0-9]{3})-[0-9]{3,4}-([0-9]{4})', '$1-****-$2');

ALTER TABLE lakehouse.analytics.daily_sales_by_region
    RENAME COLUMN total_amount TO total_paid_amount;
```

### 검증
- Trino 문서와 테스트에서 모은 SQL 2,919개와 임의로 만든 조건 6,000개를 옵션 조합 8가지로 포맷하고 의미가 그대로인지 Trino 공식 파서로 확인했습니다.
- 새 옵션이 DBeaver 26.3.1(Linux)의 설정 화면에 나오는 것을 확인했습니다.

## 0.6.1 (2026-12-29)

### 추가
- `AND`, `OR`로 이어지는 `WHEN` 조건이 길면 `WHERE`처럼 `WHEN` 아래에 한 줄에 하나씩 씁니다. `FILTER (WHERE ...)`, `MERGE`의 `WHEN`, 함수의 `IF`, `WHILE`, `UNTIL`도 같습니다. (`breakWhen`)
- `CASE`의 `THEN`을 항상 다음 줄에 쓰는 옵션을 추가했습니다. 기본값은 꺼짐입니다. (`breakThen`)
- 괄호로 묶은 긴 조건을 한 단계 들여써서 한 줄에 하나씩 씁니다. (`breakParentheses`)
- `OR`와 섞인 `AND`에 괄호를 넣습니다. 계산 순서는 바뀌지 않습니다. (`addParentheses`)
- 비표준 연산자 `!=`를 `<>`로 바꿉니다. (`standardOperators`)
- 줄 나누는 방식을 정하는 주석을 함수 인자에도 쓸 수 있습니다.

### 변경
- **`-- renkov: list` 주석의 이름이 `-- renkov: wrap`으로 바뀌었습니다.** `list`는 더 이상 동작하지 않으므로 `wrap fill`, `wrap 3`, `wrap keep`으로 고쳐야 합니다.
- 긴 `WHEN ... THEN ...`은 먼저 `THEN` 앞에서 나누고 그래도 넘치는 쪽만 괄호 안을 나눕니다. `WHEN`의 괄호가 나뉘면 `THEN`은 닫는 괄호 뒤에 붙습니다.

### 수정
- 목록을 채우거나 `N`개씩 놓을 때 `('value')` 같은 행이 줄 끝에서 괄호 안쪽이 갈라지던 문제를 고쳤습니다. 이제 행이 통째로 다음 줄로 넘어갑니다.

### 예시
```sql
SELECT
    CASE
        WHEN
            order_status = 'shipped'
            AND delivered_at IS NOT NULL
            AND delivered_at < CURRENT_DATE
        THEN 'done'
        WHEN regexp_like(phone_number, '^01[016789]-[0-9]{3,4}-[0-9]{4}$')
            THEN regexp_replace(phone_number, '-[0-9]{3,4}-', '-****-')
    END AS result,
    coalesce(
        -- renkov: wrap 2
        home_phone, home_phone_note,
        work_phone, work_phone_note
    ) AS phone
FROM
    customers
WHERE
    country_code <> 'KR'
    OR (grade = 'vip' AND amount > 10000)
    OR (
        customer_name LIKE 'kim%'
        OR customer_name LIKE 'lee%'
        OR customer_name LIKE 'park%'
    );

VALUES
    -- renkov: wrap fill
    ('value'), ('value'), ('value'), ('value'), ('value'), ('value'), ('value'),
    ('value'), ('value'), ('value');
```

### 검증
- Trino 문서와 테스트에서 모은 SQL 2,919개와 임의로 만든 조건 12,000개를 옵션 조합 8가지로 포맷하고 의미가 그대로인지 Trino 공식 파서로 확인했습니다.
- 새 옵션이 DBeaver 26.3.1(Linux)의 설정 화면에 나오는 것을 확인했습니다.

## 0.6.0 (2026-12-29)

게시하지 않은 0.5.1의 내용을 포함해 0.5.0 이후의 모든 변경입니다.

### 추가
- 데이터 타입을 정식 이름으로 씁니다. `INT`는 `INTEGER`, `DOUBLE PRECISION`은 `DOUBLE`, `ARRAY<T>`는 `ARRAY(T)`, `MAP<K, V>`는 `MAP(K, V)`로 바꿉니다. 생략된 정밀도는 채우지 않습니다. (`fullTypeNames`)
- 줄바꿈 모양을 고르는 옵션 14개를 추가했습니다. `breakWith`, `breakSubqueries`, `breakConditions`, `breakOn`, `breakGroupBy`, `breakValues`, `breakArguments`, `breakAlias`, `breakSet`, `breakColumns`, `breakProperties`, `breakTableFunctions`, `breakFunctions`, `indentFunctions`
- VS Code 설정을 종류별로 묶고 DBeaver 설정 화면을 탭으로 나눴습니다.
- README에 전체 옵션 표와 줄을 나누는 규칙을 적었습니다.

### 변경
- `SET`, `SET PROPERTIES`, `WITH SESSION`, `WINDOW`, `MEASURES`, `SUBSET`, `DEFINE`과 `WITH (...)` 속성은 하나뿐이어도 줄을 바꿉니다.
- 긴 `IN (...)`은 항상 괄호 안에서 나눕니다.
- 긴 `BETWEEN`은 `BETWEEN` 앞에서, 그래도 길면 `AND` 앞에서 나눕니다.
- 긴 `JOIN` 조건은 `ON`부터 다음 줄로 내리고 긴 테이블 별칭도 다음 줄로 내립니다.
- 긴 `FILTER`, `OVER`, `WITHIN GROUP`은 괄호 안에서 나누고 별칭은 `)` 뒤에 둡니다.
- `OVER`가 붙은 긴 계산식은 연산자 앞에서 먼저 나눕니다.
- SQL 루틴의 `CASE` 문을 `IF` 문과 같은 모양으로 나눕니다.

### 수정
- 긴 `GRANT`, `REVOKE`, `DENY`의 줄바꿈이 어색하던 문제를 고쳤습니다.
- 절 끝의 `/* */` 주석이 다음 절로 넘어가던 문제를 고쳤습니다.

### 예시
```sql
CREATE TABLE t (
    id INTEGER,
    score DOUBLE,
    tags ARRAY(INTEGER)
)
WITH (
    format = 'ORC'
);

UPDATE t
SET
    score = 1
WHERE
    id
        BETWEEN date_diff('day', some_long_start_column, CURRENT_DATE)
        AND date_diff('day', some_long_end_column, CURRENT_DATE);

GRANT SELECT, INSERT, UPDATE, DELETE
    ON some_catalog.some_schema.some_table_name
    TO USER some_user_name
    WITH GRANT OPTION;
```

### 검증
- Trino 저장소에서 모은 SQL 2,919개와 여기에 주석을 섞은 3벌을 옵션 조합 8가지로 포맷했고 Trino 공식 파서로 비교해 의미가 달라진 문장이 없음을 확인했습니다.
- DBeaver 26.3.1(Linux)에서 새 설정 화면의 미리보기와 저장을 확인했습니다.

## 0.5.0 (2026-12-29)

### 추가
- DBeaver 설정 화면에서 옵션을 바꿀 수 있습니다. 포맷터로 `Renkov (trino)`를 고르면 나타나며 기존 `renkov.properties`도 그대로 쓸 수 있습니다.

### 변경
- 함수의 `RETURNS`, 속성, 구현부를 `FUNCTION` 아래에 같은 깊이로 들여 씁니다.
- `WITH` 다음에 줄을 바꾸고 CTE를 한 단계 들여 씁니다.
- 긴 함수 호출을 덜 나누는 방법부터 차례로 시도합니다.
  1. 별칭만 넘치면 별칭을 다음 줄로 내립니다.
  2. 인자를 한 줄에 모아 괄호 안으로 내립니다.
  3. 그래도 넘치거나 인자 안에 다른 호출이 있으면 하나씩 나눕니다.
- DBeaver에서 `renkov.properties`의 모르는 이름이나 잘못된 값은 무시합니다. 전에는 포맷이 되지 않았습니다.

### 예시
```sql
WITH
    recent AS (
        SELECT
            max_by(
                orders.customer_full_name_kr, orders.order_created_at_timestamp
            ) AS last_customer
        FROM
            orders
    )
SELECT
    *
FROM
    recent;
```

### 검증
- Trino 공식 파서로 SQL 2,919개의 포맷 전후 의미가 같은지 여러 옵션 조합으로 확인했습니다.
- DBeaver 26.3.1(Linux)에서 설정 화면을 확인했습니다.

## 0.4.0 (2026-12-29)

### 추가
- 목록(`IN`, `ARRAY`, `GROUP BY`, `ORDER BY` 등)이 줄 너비를 넘으면 한 줄에 하나씩 씁니다. (`breakLists`, 기본값 켜짐)
- 문장 끝에 빠진 `;`를 넣습니다. (`addSemicolon`, 기본값 켜짐. DBeaver와 표준 입력에서는 기본값 꺼짐)
- 포맷 제외 주석
  - `-- renkov: ignore`: 바로 아래의 문장, 컬럼, 조건 등 하나를 그대로 둡니다.
  - `-- renkov: ignore-start` / `-- renkov: ignore-end`: 사이의 내용을 그대로 둡니다.
- 목록 배치 주석: 목록의 첫 값 바로 윗줄에 씁니다.
  - `-- renkov: list fill`: 줄 너비까지 채웁니다.
  - `-- renkov: list 3`: 한 줄에 3개씩 열을 맞춥니다.
  - `-- renkov: list keep`: 직접 나눈 줄바꿈을 유지합니다.

### 변경
- 기본 줄 너비가 100에서 80으로 바뀌었습니다. 이전처럼 쓰려면 `lineWidth`를 100으로 설정하세요.
- 함수의 구현부(`RETURN`, `BEGIN ... END`)를 한 단계 들여 씁니다.

### 수정
- `CREATE VIEW ... WITH` 뒤에 괄호가 없으면 포맷터가 멈추던 문제를 고쳤습니다.
- `;` 없이 다음 줄에 이어진 `EXPLAIN`을 별칭으로 잘못 읽던 문제를 고쳤습니다.

### 예시
```sql
SELECT
    a.id,
    -- renkov: ignore
    (a.x*0.3 + a.y*0.7)   as score
FROM
    t AS a
WHERE
    a.status IN (
        -- renkov: list 3
        'paid', 'shipped', 'delivered',
        'returned', 'cancelled'
    );
```

### 검증
- Trino 공식 파서로 SQL 2,919개의 포맷 전후 의미가 같은지 여러 옵션 조합으로 확인했습니다.

## 0.3.0 (2026-12-29)

### 추가
줄바꿈과 `AS` 스타일을 각각 켜고 끌 수 있습니다. 기본값은 모두 켜짐입니다.

| 내용 | VS Code | DBeaver (`renkov.properties`) |
| --- | --- | --- |
| `SELECT` 줄바꿈 | `renkov.breakSelect` | `break-select` |
| `FROM` 줄바꿈 | `renkov.breakFrom` | `break-from` |
| `WHERE`, `HAVING` 줄바꿈 | `renkov.breakWhere` | `break-where` |
| `CASE ... END` 줄바꿈 | `renkov.breakCase` | `break-case` |
| 생략된 `AS` 넣기 | `renkov.addAs` | `add-as` |

### 변경
- 짧은 문장도 기본으로 여러 줄로 나눕니다. 서브쿼리에도 적용됩니다.
- `JOIN`은 `FROM` 아래에 들여 씁니다.
- 함수 이름의 기본값이 소문자로 바뀌었습니다. `cast`와 `try_cast`도 포함됩니다. 이전처럼 입력한 대로 두려면 VS Code에서 `renkov.functionCase`를 `preserve`로 설정하세요.

### 예시
```sql
SELECT
    CASE
        WHEN o.x = 1 THEN 'Y'
    END AS flag
FROM
    orders AS o
WHERE
    o.id > 10
```

### 검증
- SQL 2,919개를 포맷한 뒤 Trino 공식 파서로 비교해, 의미가 달라진 것이 없음을 확인했습니다.

## 0.2.0 (2026-12-29)

### 추가
- exe 없이 쓸 수 있는 DBeaver 플러그인 `renkov-dbeaver.zip` (순수 Java)

### 변경
- macOS용 실행 파일은 이번 버전부터 제공하지 않습니다.

### DBeaver 플러그인 설치
1. zip을 풀지 않고 **Help > Install New Software > Add > Archive**에서 선택해 설치
2. 재시작 후 **Editors > SQL Editor > Formatting**에서 `Renkov (trino)` 선택
3. `Ctrl+Shift+F`로 포맷

### 알려진 제한
- 플러그인에 서명이 없어 설치 중 신뢰 여부를 묻는 창이 나옵니다.
- DBeaver 26.3.1(Linux)에서 확인했으며 Windows에서는 아직 확인하지 않았습니다.

## 0.1.0 (2026-12-27)

Trino SQL 포맷터의 첫 릴리즈입니다.

### 주요 기능
- SELECT, DDL, DML, `WITH FUNCTION` 사용자 정의 함수, `MATCH_RECOGNIZE` 등 Trino SQL 포맷
- VS Code에서 `.sql` 파일 저장 시 자동 포맷
- DBeaver External formatter로 사용할 수 있는 실행 파일 제공 (Windows, macOS, Linux)
- 문법이 틀린 문장은 원본 그대로 유지하고 VS Code에 오류 위치 표시

### 기본 스타일
키워드와 타입 대문자, 들여쓰기 4칸, 줄 끝 콤마, 줄 너비 100. 모두 설정에서 바꿀 수 있습니다.

### 검증과 성능
- Trino 공식 저장소에서 모은 SQL 2,919개를 포맷한 뒤 Trino 484 공식 파서로 비교해, 의미가 달라진 것이 없음을 확인
- 약 100줄 파일은 1ms 안팎, 620KB 파일은 약 50ms

### 설치
- **VS Code:** `renkov.vsix`를 내려받아 확장 화면의 `...` 메뉴에서 "VSIX에서 설치" 선택
- **DBeaver:** 운영체제에 맞는 zip을 풀고 [README](https://github.com/anarchy54/renkov#dbeaver)를 따라 등록

### 알려진 제한
- 실행 파일에 코드 서명이 없어 보안 정책에 따라 실행이 차단될 수 있습니다.
- DBeaver 앱에서의 실제 동작은 아직 확인하지 않았습니다.
