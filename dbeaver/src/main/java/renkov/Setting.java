package renkov;

import java.util.List;
import java.util.Map;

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

    static final List<Setting> ALL = List.of(
        number("line-width", 80, 20, 1000, "Line width", "줄 너비"),
        number("indent-width", 4, 1, 16, "Indent width", "들여쓰기 칸 수"),
        choice("keyword-case", CASES, "upper", "Keyword case", "키워드 대소문자"),
        choice("type-case", CASES, "upper", "Type case", "타입 대소문자"),
        choice("function-case", CASES, "lower", "Function case", "함수 대소문자"),
        choice("comma-style", List.of("trailing", "leading"), "trailing", "Commas", "쉼표 위치"),
        flag("break-select", true, "Always break after SELECT", "SELECT 뒤에서 항상 줄바꿈"),
        flag("break-from", true, "Always break after FROM", "FROM 뒤에서 항상 줄바꿈"),
        flag("break-where", true, "Always break after WHERE, HAVING", "WHERE, HAVING 뒤에서 항상 줄바꿈"),
        flag("break-case", true, "Always break CASE ... END", "CASE ... END 항상 여러 줄로"),
        flag("break-lists", true, "One item per line in long lists", "긴 목록은 한 줄에 하나씩"),
        flag("add-as", true, "Add missing AS to aliases", "별칭 앞에 빠진 AS 넣기"),
        flag("use-tabs", false, "Indent with tabs", "탭으로 들여쓰기"),
        // Off, because DBeaver usually passes one query without the semicolon behind it, and
        // there is no way to tell. Another one would be added every time.
        flag("add-semicolon", false, "Add missing ; (for whole scripts only)", "빠진 ; 넣기 (스크립트 전체를 포맷할 때만)"));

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
