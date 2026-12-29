package renkov;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Map;

/** Formats standard input, for {@code java -jar} as an external formatter. */
public final class Main {
    private Main() {}

    public static void main(String[] args) throws IOException {
        byte[] input = System.in.readAllBytes();
        byte[] output = input;
        try {
            Map<String, String> options = Options.fromHome();
            // The input can be a part of a script, see Setting.
            options.putIfAbsent("add-semicolon", "false");
            for (int i = 0; i < args.length; i++) {
                String[] option = args[i].replaceFirst("^--", "").split("=", 2);
                options.put(option[0], option.length == 2 ? option[1] : args[++i]);
            }
            Charset charset = charset(input);
            String text = new String(input, charset);
            Renkov.Result result = Renkov.shared().format(text, options);
            for (String problem : result.problems) {
                System.err.println("not formatted: " + problem);
            }
            output = result.text.getBytes(charset);
        } catch (Exception e) {
            // Formatting must never cost anyone their script.
            System.err.println("renkov: " + e);
        }
        System.out.write(output);
        System.out.flush();
    }

    /** UTF-8, or the encoding of the system, like MS949 on a Korean Windows, if it is not that. */
    private static Charset charset(byte[] input) throws IOException {
        String system = System.getProperty("native.encoding", Charset.defaultCharset().name());
        for (Charset charset : new Charset[] {StandardCharsets.UTF_8, Charset.forName(system)}) {
            try {
                // This reports what cannot be decoded, unlike the constructor of String.
                String text = charset.newDecoder().decode(ByteBuffer.wrap(input)).toString();
                if (Arrays.equals(text.getBytes(charset), input)) {
                    return charset;
                }
            } catch (CharacterCodingException e) {
                // Try the next one.
            }
        }
        throw new IOException("the input is neither UTF-8 nor " + system);
    }
}
