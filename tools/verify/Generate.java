import io.trino.grammar.sql.SqlBaseParser;
import io.trino.sql.parser.SqlParser;
import org.antlr.v4.runtime.Vocabulary;
import org.antlr.v4.runtime.atn.ATN;
import org.antlr.v4.runtime.atn.ATNState;
import org.antlr.v4.runtime.atn.NotSetTransition;
import org.antlr.v4.runtime.atn.RuleStopState;
import org.antlr.v4.runtime.atn.RuleTransition;
import org.antlr.v4.runtime.atn.Transition;
import org.antlr.v4.runtime.atn.WildcardTransition;
import org.antlr.v4.runtime.misc.IntervalSet;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;

/// Writes random statements that Trino can parse, by walking through Trino's own grammar.
///
/// usage: Generate SEED COUNT OUT
public class Generate
{
    private static final ATN GRAMMAR = SqlBaseParser._ATN;
    private static final Vocabulary VOCABULARY = SqlBaseParser.VOCABULARY;
    private static final int UNREACHABLE = 1_000_000;
    private static final String[] NAMES = {"a", "b", "c", "t1", "orders", "customer_name", "created_at", "a_rather_long_column_name"};
    private static final String[] STRINGS = {"'x'", "'a long string literal with words'", "'it''s'", "''", "'2024-01-01'"};

    /// The least number of tokens from a state to the end of its rule.
    private final int[] cost = new int[GRAMMAR.states.size()];
    private final Random random;
    private StringBuilder sql;
    /// Tokens that may still be spent on long alternatives.
    private int budget;

    private Generate(long seed)
    {
        random = new Random(seed);
        Arrays.fill(cost, UNREACHABLE);
        for (boolean changed = true; changed; ) {
            changed = false;
            for (ATNState state : GRAMMAR.states) {
                int least = state instanceof RuleStopState ? 0 : Arrays.stream(state.getTransitions()).mapToInt(this::cost).min().orElse(UNREACHABLE);
                if (least < cost[state.stateNumber]) {
                    cost[state.stateNumber] = least;
                    changed = true;
                }
            }
        }
    }

    private static boolean isToken(Transition t)
    {
        return switch (t.getSerializationType()) {
            case Transition.ATOM, Transition.RANGE, Transition.SET, Transition.NOT_SET, Transition.WILDCARD -> true;
            default -> false;
        };
    }

    private int cost(Transition t)
    {
        int rest = t instanceof RuleTransition rule ? cost[rule.followState.stateNumber] : isToken(t) ? 1 : 0;
        return Math.min(UNREACHABLE, rest + cost[t.target.stateNumber]);
    }

    private <T> T any(T[] from)
    {
        return from[random.nextInt(from.length)];
    }

    private String token(int type)
    {
        String name = VOCABULARY.getSymbolicName(type);
        return switch (name == null ? "" : name) {
            case "IDENTIFIER", "BACKQUOTED_IDENTIFIER", "DIGIT_IDENTIFIER" -> any(NAMES);
            case "QUOTED_IDENTIFIER" -> "\"Q x\"";
            case "STRING" -> any(STRINGS);
            case "UNICODE_STRING" -> "U&'\\00e9'";
            case "BINARY_LITERAL" -> "X'0A'";
            case "INTEGER_VALUE" -> String.valueOf(random.nextInt(1, 2000));
            case "DECIMAL_VALUE" -> "1.5";
            case "DOUBLE_VALUE" -> "1e5";
            case "DOLLAR_STRING" -> "$$ body\n  x $$";
            case "EOF" -> "";
            default -> {
                String literal = VOCABULARY.getLiteralName(type);
                yield literal == null ? name : literal.substring(1, literal.length() - 1);
            }
        };
    }

    private void write(String token)
    {
        if (!token.isEmpty()) {
            budget--;
            sql.append(token).append(' ');
        }
    }

    private void rule(ATNState state)
    {
        while (!(state instanceof RuleStopState)) {
            int least = Arrays.stream(state.getTransitions()).mapToInt(this::cost).min().orElseThrow();
            Transition[] possible = Arrays.stream(state.getTransitions())
                    .filter(t -> cost(t) == least || cost(t) <= budget)
                    .toArray(Transition[]::new);
            Transition t = any(possible);
            if (t instanceof RuleTransition rule) {
                budget--;
                // Names are mostly not keywords.
                if (SqlBaseParser.ruleNames[t.target.ruleIndex].equals("nonReserved") && random.nextInt(4) > 0) {
                    write(any(NAMES));
                }
                else {
                    rule(t.target);
                }
                state = rule.followState;
                continue;
            }
            if (t instanceof NotSetTransition || t instanceof WildcardTransition) {
                write("x");
            }
            else if (isToken(t)) {
                IntervalSet types = t.label();
                write(token(types.get(random.nextInt(types.size()))));
            }
            state = t.target;
        }
    }

    public static void main(String[] args)
            throws Exception
    {
        Generate generate = new Generate(Long.parseLong(args[0]));
        SqlParser parser = new SqlParser();
        ATNState statement = GRAMMAR.ruleToStartState[SqlBaseParser.RULE_statement];
        List<String> out = new ArrayList<>();
        int count = Integer.parseInt(args[1]);
        for (int tries = 0; out.size() < count; tries++) {
            if (tries > 20 * count) {
                throw new IllegalStateException("the grammar gives too few valid statements");
            }
            generate.sql = new StringBuilder();
            generate.budget = generate.random.nextInt(10, 140);
            try {
                generate.rule(statement);
                String sql = generate.sql.toString().trim();
                // Without `x[*]`, which Verify cannot compare: Trino's trees have no text for it.
                parser.createStatement(sql).toString();
                // `f(DOUBLE PRECISION)` is a type without a name for Trino or a parameter `double`.
                if (!sql.contains("FUNCTION") || !sql.contains("DOUBLE PRECISION")) {
                    out.add(sql);
                }
            }
            catch (RuntimeException | StackOverflowError ignored) {
            }
        }
        Files.writeString(Path.of(args[2]), String.join("\0", out));
    }
}
