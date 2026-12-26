package renkov;

import java.io.IOException;
import java.io.Reader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Properties;

/** Options as in {@code renkov --help}, for example {@code line-width}. */
final class Options {
    private Options() {}

    /** Reads {@code renkov.properties} in the home directory, if there is one. */
    static Map<String, String> fromHome() throws IOException {
        Path file = Path.of(System.getProperty("user.home"), "renkov.properties");
        Map<String, String> options = new LinkedHashMap<>();
        if (Files.isRegularFile(file)) {
            Properties properties = new Properties();
            try (Reader reader = Files.newBufferedReader(file)) {
                properties.load(reader);
            }
            for (String name : properties.stringPropertyNames()) {
                options.put(name, properties.getProperty(name).trim());
            }
        }
        return options;
    }
}
