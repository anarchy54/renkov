import io.trino.sql.parser.SqlParser;
import io.trino.sql.tree.Node;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/// Checks formatted SQL with Trino's own parser.
///
///   filter IN OUT          keeps what Trino can parse; expressions become queries
///   compare BEFORE AFTER   the syntax trees have to be equal
///   compare-ci BEFORE AFTER   the same, ignoring the case of type and function names
public class Verify
{
    private static final SqlParser PARSER = new SqlParser();

    /// The trees of these contain privileges as written, for example `select`.
    private static final Set<String> KEEPS_KEYWORD_TEXT = Set.of("Grant", "Deny", "Revoke", "ShowGrants", "Prepare");

    private static Node parse(String sql)
    {
        try {
            return PARSER.createStatement(sql);
        }
        catch (RuntimeException e) {
            return PARSER.createFunctionSpecification(sql);
        }
    }

    private static String strip(String sql)
    {
        return sql.replaceFirst(";\\s*$", "");
    }

    public static void main(String[] args)
            throws Exception
    {
        String[] a = Files.readString(Path.of(args[1])).split("\0", -1);
        if (args[0].equals("filter")) {
            List<String> valid = new ArrayList<>();
            for (String sql : a) {
                for (String candidate : List.of(strip(sql), "SELECT " + sql, "SELECT * FROM t MATCH_RECOGNIZE (PATTERN (" + sql + ") DEFINE a AS true)", "SELECT CAST(x AS " + sql + ")")) {
                    try {
                        parse(candidate);
                        valid.add(candidate);
                        break;
                    }
                    catch (RuntimeException ignored) {
                    }
                }
            }
            Files.writeString(Path.of(args[2]), String.join("\0", valid));
            System.out.println(valid.size() + " of " + a.length + " are valid SQL");
            return;
        }
        String[] b = Files.readString(Path.of(args[2])).split("\0", -1);
        if (a.length != b.length) {
            throw new IllegalStateException("different number of scripts");
        }
        int bad = 0;
        for (int i = 0; i < a.length; i++) {
            boolean same;
            try {
                Node before = parse(a[i]);
                Node after = parse(b[i]);
                same = before.equals(after)
                        || (!args[0].equals("compare") || KEEPS_KEYWORD_TEXT.contains(before.getClass().getSimpleName()))
                        && tree(before, args[0]).equals(tree(after, args[0]));
            }
            catch (RuntimeException e) {
                System.out.println(e);
                same = false;
            }
            if (!same) {
                bad++;
                System.out.println("DIFFERENT\n" + a[i] + "\n--- after\n" + b[i] + "\n");
            }
        }
        System.out.println(a.length + " compared, " + bad + " different");
        System.exit(bad == 0 ? 0 : 1);
    }

    /** In mode {@code compare-types}, {@code INT} is the same as {@code INTEGER}. */
    private static String tree(Node node, String mode)
    {
        String tree = node.toString().toLowerCase(Locale.ROOT);
        return mode.equals("compare-types") ? tree.replaceAll("\\bint\\b", "integer") : tree;
    }
}
