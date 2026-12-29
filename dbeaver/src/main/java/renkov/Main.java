package renkov;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.Map;

/** Formats standard input, for {@code java -jar} as an external formatter. */
public final class Main {
    private Main() {}

    public static void main(String[] args) throws IOException {
        byte[] input = System.in.readAllBytes();
        byte[] output = input;
        try {
            Map<String, String> options = Options.fromHome();
            // The input can be a part of a script, see DBeaverFormatter.
            options.putIfAbsent("add-semicolon", "false");
            for (int i = 0; i < args.length; i++) {
                String[] option = args[i].replaceFirst("^--", "").split("=", 2);
                options.put(option[0], option.length == 2 ? option[1] : args[++i]);
            }
            String text = new String(input, StandardCharsets.UTF_8);
            Renkov.Result result = Renkov.shared().format(text, options);
            for (String problem : result.problems) {
                System.err.println("not formatted: " + problem);
            }
            output = result.text.getBytes(StandardCharsets.UTF_8);
        } catch (Exception e) {
            // Formatting must never cost anyone their script.
            System.err.println("renkov: " + e);
        }
        System.out.write(output);
        System.out.flush();
    }
}
