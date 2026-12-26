package renkov;

import com.dylibso.chicory.runtime.ExportFunction;
import com.dylibso.chicory.runtime.Instance;
import com.dylibso.chicory.runtime.Memory;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/**
 * Calls the formatter. It is the same Rust code as everywhere else, translated to
 * JVM bytecode when the jar is built. See crates/wasm for the interface.
 */
final class Renkov {
    /** Memory of an instance never shrinks, so a huge script costs a new instance. */
    private static final int MAX_IDLE_PAGES = 16 * 16;

    /** Deeply nested SQL needs more stack than DBeaver's threads have. */
    private static final long STACK_SIZE = 64L << 20;

    static final class Result {
        final String text;
        /** Why statements were left as they are. */
        final List<String> problems;

        Result(String text, List<String> problems) {
            this.text = text;
            this.problems = problems;
        }
    }

    private static final Renkov SHARED = new Renkov();

    private Instance instance;

    static Renkov shared() {
        return SHARED;
    }

    synchronized Result format(String text, Map<String, String> options) throws Exception {
        Result[] result = new Result[1];
        Throwable[] error = new Throwable[1];
        Thread worker = new Thread(null, () -> {
            try {
                result[0] = run(text, options);
            } catch (Throwable t) {
                error[0] = t;
            }
        }, "renkov", STACK_SIZE);
        worker.setDaemon(true);
        worker.start();
        worker.join();
        if (error[0] != null) {
            // The instance may be in any state.
            instance = null;
            throw new Exception(error[0]);
        }
        return result[0];
    }

    private Result run(String text, Map<String, String> options) {
        if (instance == null) {
            instance = Instance.builder(Core.load()).withMachineFactory(Core::create).build();
        }
        Memory memory = instance.memory();
        ExportFunction dealloc = instance.export("dealloc");
        StringBuilder lines = new StringBuilder();
        options.forEach((name, value) -> lines.append(name).append('=').append(value).append('\n'));
        byte[] input = text.getBytes(StandardCharsets.UTF_8);
        byte[] settings = lines.toString().getBytes(StandardCharsets.UTF_8);

        int inputPtr = write(input);
        int settingsPtr = write(settings);
        int out = (int) instance.export("format")
                .apply(inputPtr, input.length, settingsPtr, settings.length, 0, input.length)[0];
        dealloc.apply(inputPtr, input.length);
        dealloc.apply(settingsPtr, settings.length);

        int size = memory.readInt(out);
        int textLength = memory.readInt(out + 4);
        int problemsLength = memory.readInt(out + 8);
        String formatted = memory.readString(out + 12, textLength);
        List<String> problems = new ArrayList<>();
        if (problemsLength > 0) {
            for (String line : memory.readString(out + 12 + textLength, problemsLength).split("\n")) {
                problems.add(line.split("\t", 3)[2]);
            }
        }
        dealloc.apply(out, size);
        if (memory.pages() > MAX_IDLE_PAGES) {
            instance = null;
        }
        return new Result(formatted, problems);
    }

    private int write(byte[] bytes) {
        int ptr = (int) instance.export("alloc").apply(bytes.length)[0];
        instance.memory().write(ptr, bytes);
        return ptr;
    }
}
