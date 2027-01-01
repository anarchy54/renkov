package renkov;

import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

/** An option as shown in DBeaver's settings, see {@code Options} in the Rust core. */
final class Setting {
    enum Kind { FLAG, NUMBER, CHOICE }

    final String name;
    final Kind kind;
    final String standard;
    /** The values of a choice, or the smallest and the largest number. */
    final List<String> values;
    final String english;
    final String korean;

    private Setting(String name, Kind kind, String standard, List<String> values, String english, String korean) {
        this.name = name;
        this.kind = kind;
        this.standard = standard;
        this.values = values;
        this.english = english;
        this.korean = korean;
    }

    private static Setting flag(String name, boolean standard, String english, String korean) {
        return new Setting(name, Kind.FLAG, String.valueOf(standard), List.of("true", "false"), english, korean);
    }

    private static Setting number(String name, int standard, int min, int max, String english, String korean) {
        List<String> range = List.of(String.valueOf(min), String.valueOf(max));
        return new Setting(name, Kind.NUMBER, String.valueOf(standard), range, english, korean);
    }

    private static Setting choice(String name, List<String> values, String standard, String english, String korean) {
        return new Setting(name, Kind.CHOICE, standard, values, english, korean);
    }

    private static final List<String> CASES = List.of("upper", "lower", "preserve");

    /** Settings that belong together, shown on a tab. */
    static final class Section {
        final String english;
        final String korean;
        final List<Setting> settings;

        private Section(String english, String korean, Setting... settings) {
            this.english = english;
            this.korean = korean;
            this.settings = List.of(settings);
        }
    }

    static final List<Section> SECTIONS = List.of(
        new Section("General", "기본",
            number("line-width", 80, 20, 1000, "Line width", "줄 너비"),
            number("indent-width", 4, 1, 16, "Indent width", "들여쓰기 칸 수"),
            flag("use-tabs", false, "Indent with tabs", "탭으로 들여쓰기"),
            choice("comma-style", List.of("trailing", "leading"), "trailing", "Commas", "콤마 위치"),
            choice("keyword-case", CASES, "upper", "Keyword case", "키워드 대소문자"),
            choice("type-case", CASES, "upper", "Type case", "타입 대소문자"),
            choice("function-case", CASES, "lower", "Function case", "함수 대소문자"),
            flag("full-type-names", true, "Full type names (INT to INTEGER)", "타입을 정식 이름으로 (INT를 INTEGER로)"),
            flag("add-as", true, "Add missing AS to aliases", "별칭 앞에 빠진 AS 넣기"),
            flag("standard-operators", true, "Write != as <>", "!=를 <>로"),
            // Off, because DBeaver usually passes one query without the semicolon behind it, and
            // there is no way to tell. Another one would be added every time.
            flag("add-semicolon", false, "Add missing ; (for whole scripts only)", "빠진 ; 넣기 (스크립트 전체를 포맷할 때만)"),
            flag("add-error-comments", true, "Write syntax errors as comments", "문법 오류를 주석으로 넣기")),
        new Section("Queries", "쿼리",
            flag("break-with", true, "Always break after WITH", "WITH 뒤에서 항상 줄바꿈"),
            flag("break-select", true, "Always break after SELECT", "SELECT 뒤에서 항상 줄바꿈"),
            flag("break-from", true, "Always break after FROM", "FROM 뒤에서 항상 줄바꿈"),
            flag("break-on", false, "Always break at ON", "ON에서 항상 줄바꿈"),
            choice("on-style", List.of("trailing", "leading"), "trailing", "ON of long joins", "긴 조인의 ON 위치"),
            flag("break-where", true, "Always break after WHERE, HAVING", "WHERE, HAVING 뒤에서 항상 줄바꿈"),
            flag("break-conditions", true, "One condition per line (AND, OR)", "AND, OR 조건은 항상 한 줄에 하나씩"),
            flag("break-group-by", false, "Always break after GROUP BY, ORDER BY", "GROUP BY, ORDER BY 뒤에서 항상 줄바꿈"),
            flag("break-subqueries", true, "Break simple subqueries", "단순한 서브쿼리도 여러 줄로"),
            flag("break-values", true, "Always break after VALUES", "VALUES 뒤에서 항상 줄바꿈")),
        new Section("Expressions", "식",
            flag("break-case", true, "Always break CASE ... END", "CASE ... END 항상 여러 줄로"),
            flag("break-when", true, "Long conditions below WHEN, IF", "긴 조건은 WHEN, IF 아래 줄부터"),
            flag("break-then", false, "Always break at THEN", "THEN에서 항상 줄바꿈"),
            flag("break-all-then", true, "Break at every THEN if one is long", "하나라도 길면 모든 THEN에서 줄바꿈"),
            flag("break-closing-then", false, "Break at THEN after ) as well", ") 뒤의 THEN도 다음 줄에"),
            choice("then-style", List.of("indented", "aligned", "trailing"), "indented", "THEN of long branches", "긴 분기의 THEN 위치"),
            flag("break-parentheses", true, "Long conditions between ( and ) on their own lines", "괄호 안의 긴 조건은 괄호와 다른 줄에"),
            flag("break-lists", true, "One item per line in long lists", "긴 목록은 한 줄에 하나씩"),
            flag("break-arguments", false, "One argument per line in long calls", "긴 호출은 바로 인자를 한 줄에 하나씩"),
            flag("break-alias", true, "Move long aliases to the next line", "긴 별칭은 다음 줄로 내리기"),
            flag("break-operators", true, "Long calculations: one operand per line", "긴 계산식은 한 줄에 하나씩")),
        new Section("DDL, DML, functions", "DDL, DML, 함수",
            flag("break-set", true, "Always break after SET, WINDOW, DEFINE ...", "SET, WINDOW, DEFINE 등의 뒤에서 항상 줄바꿈"),
            flag("break-columns", true, "One column of CREATE TABLE per line", "CREATE TABLE의 컬럼은 한 줄에 하나씩"),
            flag("break-properties", true, "One property of WITH (...) per line", "WITH (...) 속성은 한 줄에 하나씩"),
            flag("break-table-functions", true, "Always break PIVOT, JSON_TABLE ...", "PIVOT, JSON_TABLE 등은 항상 여러 줄로"),
            flag("break-functions", true, "Always break functions", "함수 정의는 항상 여러 줄로"),
            flag("break-merge", true, "Always break before DELETE of MERGE", "MERGE의 DELETE는 항상 다음 줄에"),
            flag("break-return", true, "Long values below RETURN", "긴 값은 RETURN 아래 줄부터"),
            flag("indent-functions", true, "Indent what follows FUNCTION", "FUNCTION 아래를 들여쓰기")));

    static final List<Setting> ALL =
        SECTIONS.stream().flatMap(s -> s.settings.stream()).collect(Collectors.toUnmodifiableList());

    boolean accepts(String value) {
        if (kind != Kind.NUMBER) {
            return values.contains(value);
        }
        try {
            int n = Integer.parseInt(value);
            return n >= Integer.parseInt(values.get(0)) && n <= Integer.parseInt(values.get(1));
        } catch (NumberFormatException e) {
            return false;
        }
    }

    /** The value in {@code options}, or the default if there is none or a wrong one. */
    String in(Map<String, String> options) {
        String value = options.get(name);
        return value != null && accepts(value) ? value : standard;
    }
}
