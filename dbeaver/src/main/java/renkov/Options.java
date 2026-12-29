package renkov;

import java.io.IOException;
import java.io.StringReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Properties;

/** Options as in {@code renkov --help}, for example {@code line-width}. */
final class Options {
    private Options() {}

    /** Options that the settings page shows but has not saved, for its preview. */
    private static volatile Map<String, String> preview;

    static void preview(Map<String, String> options) {
        preview = options;
    }

    /** The options to format with. */
    static Map<String, String> current() throws IOException {
        Map<String, String> shown = preview;
        return shown != null ? shown : fromHome();
    }

    static Path file() {
        return Path.of(System.getProperty("user.home"), "renkov.properties");
    }

    /** Reads {@code renkov.properties} in the home directory, if there is one. */
    static Map<String, String> fromHome() throws IOException {
        Path file = file();
        return Files.isRegularFile(file) ? parse(text(file)) : new LinkedHashMap<>();
    }

    /** Changes options in {@code renkov.properties} and leaves its other lines as they are. */
    static void toHome(Map<String, String> changes) throws IOException {
        if (changes.isEmpty()) {
            return;
        }
        // Follows a link to the file.
        Path file = Files.exists(file()) ? file().toRealPath() : file();
        String text = Files.exists(file) ? text(file) : "";
        String newline = text.contains("\r\n") || text.isEmpty() ? System.lineSeparator() : "\n";
        Map<String, String> rest = new LinkedHashMap<>(changes);
        List<String> lines = new ArrayList<>();
        for (String line : text.isEmpty() ? new String[0] : text.split("\r?\n")) {
            Map<String, String> here = parse(line);
            String name = here.isEmpty() ? null : here.keySet().iterator().next();
            if (!changes.containsKey(name)) {
                lines.add(line);
            } else if (rest.containsKey(name)) {
                lines.add(name + "=" + rest.remove(name));
            }
        }
        rest.forEach((name, value) -> lines.add(name + "=" + value));
        // An interrupted write must not lose the old settings.
        Path next = Files.createTempFile(file.toAbsolutePath().getParent(), "renkov", ".tmp");
        try {
            Files.write(next, (String.join(newline, lines) + newline).getBytes(StandardCharsets.ISO_8859_1));
            Files.move(next, file, StandardCopyOption.REPLACE_EXISTING);
        } finally {
            Files.deleteIfExists(next);
        }
    }

    /** Options are ASCII. Comments in any encoding stay the same when written as they were read. */
    private static String text(Path file) throws IOException {
        String text = new String(Files.readAllBytes(file), StandardCharsets.ISO_8859_1);
        String mark = "\u00ef\u00bb\u00bf";
        return text.startsWith(mark) ? text.substring(mark.length()) : text;
    }

    private static Map<String, String> parse(String text) throws IOException {
        Properties properties = new Properties();
        try {
            properties.load(new StringReader(text));
        } catch (IllegalArgumentException e) {
            // A wrong escape like the one in C:\\users; only that line is ignored.
            properties.clear();
            for (String line : text.split("\r?\n")) {
                try {
                    properties.load(new StringReader(line));
                } catch (IllegalArgumentException ignored) {
                    // Not an option.
                }
            }
        }
        Map<String, String> options = new LinkedHashMap<>();
        for (String name : properties.stringPropertyNames()) {
            options.put(name, properties.getProperty(name).trim());
        }
        return options;
    }
}
