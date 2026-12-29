package renkov;

import java.util.HashMap;
import java.util.Map;
import org.jkiss.dbeaver.model.sql.format.SQLFormatter;
import org.jkiss.dbeaver.model.sql.format.SQLFormatterConfiguration;

/** The formatter that DBeaver lists in its settings, see plugin.xml. */
public class DBeaverFormatter implements SQLFormatter {
    @Override
    public String format(String source, SQLFormatterConfiguration configuration) {
        try {
            Map<String, String> found = Options.fromHome();
            Map<String, String> options = new HashMap<>();
            // Wrong ones are ignored, because there is no place to report them.
            for (Setting setting : Setting.ALL) {
                options.put(setting.name, setting.in(found));
            }
            return Renkov.shared().format(source, options).text;
        } catch (Exception e) {
            System.err.println("renkov: " + e);
            return source;
        }
    }
}
