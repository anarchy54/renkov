package renkov;

import java.util.Map;
import org.jkiss.dbeaver.model.sql.format.SQLFormatter;
import org.jkiss.dbeaver.model.sql.format.SQLFormatterConfiguration;

/** The formatter that DBeaver lists in its settings, see plugin.xml. */
public class DBeaverFormatter implements SQLFormatter {
    @Override
    public String format(String source, SQLFormatterConfiguration configuration) {
        try {
            Map<String, String> options = Options.fromHome();
            return Renkov.shared().format(source, options).text;
        } catch (Exception e) {
            System.err.println("renkov: " + e);
            return source;
        }
    }
}
