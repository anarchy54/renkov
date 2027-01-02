package renkov;

import java.io.IOException;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import org.eclipse.jface.dialogs.DialogPage;
import org.eclipse.swt.SWT;
import org.eclipse.swt.events.SelectionListener;
import org.eclipse.swt.layout.GridData;
import org.eclipse.swt.layout.GridLayout;
import org.eclipse.swt.widgets.Button;
import org.eclipse.swt.widgets.Combo;
import org.eclipse.swt.widgets.Composite;
import org.eclipse.swt.widgets.Control;
import org.eclipse.swt.widgets.Group;
import org.eclipse.swt.widgets.Label;
import org.eclipse.swt.widgets.Spinner;
import org.eclipse.swt.widgets.TabFolder;
import org.eclipse.swt.widgets.TabItem;
import org.jkiss.dbeaver.model.preferences.DBPPreferenceStore;
import org.jkiss.dbeaver.model.sql.registry.SQLFormatterDescriptor;
import org.jkiss.dbeaver.ui.editors.sql.preferences.format.SQLFormatterConfigurator;

/**
 * The options in DBeaver's settings, below the choice of the formatter. They are kept in
 * {@code renkov.properties} only, so that the file and this page always agree.
 */
public class SettingsPage extends DialogPage implements SQLFormatterConfigurator {
    private static final boolean KOREAN = Locale.getDefault().getLanguage().equals("ko");

    private final Map<Setting, Control> controls = new LinkedHashMap<>();
    private Label status;
    private Runnable changed = () -> {};
    private boolean loading;
    /** DBeaver is told about a change, and only wants the settings for the preview. */
    private boolean previewing;

    @Override
    public void configure(SQLFormatterDescriptor formatter, Runnable changeListener) {
        changed = changeListener;
    }

    @Override
    public void createControl(Composite parent) {
        Group group = new Group(parent, SWT.NONE);
        group.addDisposeListener(e -> Options.preview(null));
        group.setText(KOREAN ? "Renkov 설정" : "Renkov settings");
        group.setLayout(new GridLayout(2, false));
        group.setLayoutData(new GridData(GridData.FILL_HORIZONTAL));

        SelectionListener listener = SelectionListener.widgetSelectedAdapter(e -> {
            if (!loading) {
                showPreview();
            }
        });
        // Tabs, because all of them at once would need a very tall window.
        TabFolder tabs = new TabFolder(group, SWT.NONE);
        tabs.setLayoutData(new GridData(SWT.FILL, SWT.CENTER, true, false, 2, 1));
        for (Setting.Section section : Setting.SECTIONS) {
            Composite page = new Composite(tabs, SWT.NONE);
            page.setLayout(new GridLayout(1, false));
            TabItem tab = new TabItem(tabs, SWT.NONE);
            tab.setText(KOREAN ? section.korean : section.english);
            tab.setControl(page);
            Composite values = null;
            Composite checks = null;
            for (Setting setting : section.settings) {
                Composite place;
                if (setting.kind == Setting.Kind.FLAG) {
                    place = checks = checks == null ? row(page, 2) : checks;
                } else {
                    place = values = values == null ? row(page, 4) : values;
                }
                controls.put(setting, createControl(place, setting, listener));
            }
        }

        status = new Label(group, SWT.WRAP);
        GridData wide = new GridData(SWT.FILL, SWT.CENTER, true, false);
        wide.widthHint = 300;
        status.setLayoutData(wide);
        status.setText((KOREAN ? "저장 위치: " : "Stored in ") + Options.file());
        Button reset = new Button(group, SWT.PUSH);
        reset.setText(KOREAN ? "기본값으로" : "Reset");
        reset.setLayoutData(new GridData(SWT.END, SWT.CENTER, false, false));
        reset.addSelectionListener(SelectionListener.widgetSelectedAdapter(e -> {
            show(Map.of());
            showPreview();
        }));
        setControl(group);
    }

    /** DBeaver answers with {@link #saveSettings} at once and formats its example. */
    private void showPreview() {
        previewing = true;
        try {
            changed.run();
        } finally {
            previewing = false;
        }
    }

    private static Composite row(Composite parent, int columns) {
        Composite row = new Composite(parent, SWT.NONE);
        GridLayout layout = new GridLayout(columns, false);
        layout.marginWidth = 0;
        layout.marginHeight = 0;
        layout.horizontalSpacing = 12;
        row.setLayout(layout);
        row.setLayoutData(new GridData(SWT.BEGINNING, SWT.CENTER, false, false));
        return row;
    }

    private static Control createControl(Composite parent, Setting setting, SelectionListener listener) {
        String text = KOREAN ? setting.korean : setting.english;
        if (setting.kind == Setting.Kind.FLAG) {
            Button check = new Button(parent, SWT.CHECK);
            check.setText(text);
            check.addSelectionListener(listener);
            return check;
        }
        new Label(parent, SWT.NONE).setText(text);
        if (setting.kind == Setting.Kind.NUMBER) {
            Spinner spinner = new Spinner(parent, SWT.BORDER);
            spinner.setMinimum(Integer.parseInt(setting.values.get(0)));
            spinner.setMaximum(Integer.parseInt(setting.values.get(1)));
            spinner.addSelectionListener(listener);
            return spinner;
        }
        Combo combo = new Combo(parent, SWT.DROP_DOWN | SWT.READ_ONLY);
        for (String value : setting.values) {
            combo.add(label(value));
        }
        combo.addSelectionListener(listener);
        return combo;
    }

    private static String label(String value) {
        switch (value) {
            case "upper": return KOREAN ? "대문자" : "Upper case";
            case "lower": return KOREAN ? "소문자" : "Lower case";
            case "preserve": return KOREAN ? "그대로" : "Unchanged";
            case "leading": return KOREAN ? "줄 앞" : "Start of line";
            case "indented": return KOREAN ? "다음 줄에 들여쓰기" : "Next line, indented";
            case "aligned": return KOREAN ? "다음 줄, WHEN과 같은 위치" : "Next line, below WHEN";
            default: return KOREAN ? "줄 끝" : "End of line";
        }
    }

    /**
     * Defaults are not asked for by the user here: DBeaver also wants them when this
     * formatter is selected, and saves them at once. There is a button for that.
     */
    @Override
    public void loadSettings(DBPPreferenceStore preferences, boolean useDefaults) {
        Options.preview(null);
        try {
            show(Options.fromHome());
        } catch (IOException e) {
            failed(e);
        }
    }

    /** Writes the file for OK and Apply only, so that Cancel leaves it as it was. */
    @Override
    public void saveSettings(DBPPreferenceStore preferences) {
        if (controls.isEmpty() || getControl().isDisposed()) {
            return;
        }
        if (previewing) {
            Map<String, String> shown = new HashMap<>();
            controls.forEach((setting, control) -> shown.put(setting.name, value(control, setting.values)));
            Options.preview(shown);
            return;
        }
        Options.preview(null);
        try {
            Map<String, String> old = Options.fromHome();
            Map<String, String> changes = new HashMap<>();
            for (Map.Entry<Setting, Control> entry : controls.entrySet()) {
                Setting setting = entry.getKey();
                String value = value(entry.getValue(), setting.values);
                if (!value.equals(old.getOrDefault(setting.name, setting.standard))) {
                    changes.put(setting.name, value);
                }
            }
            Options.toHome(changes);
        } catch (IOException e) {
            failed(e);
        }
    }

    /** For settings of single connections, which this formatter does not have. */
    @Override
    public void resetSettings(DBPPreferenceStore preferences) {}

    private void show(Map<String, String> options) {
        loading = true;
        for (Map.Entry<Setting, Control> entry : controls.entrySet()) {
            Setting setting = entry.getKey();
            String value = setting.in(options);
            Control control = entry.getValue();
            if (control instanceof Button) {
                ((Button) control).setSelection(value.equals("true"));
            } else if (control instanceof Spinner) {
                ((Spinner) control).setSelection(Integer.parseInt(value));
            } else {
                ((Combo) control).select(setting.values.indexOf(value));
            }
        }
        loading = false;
    }

    private static String value(Control control, List<String> values) {
        if (control instanceof Button) {
            return String.valueOf(((Button) control).getSelection());
        }
        if (control instanceof Spinner) {
            return String.valueOf(((Spinner) control).getSelection());
        }
        return values.get(((Combo) control).getSelectionIndex());
    }

    private void failed(IOException e) {
        status.setText((KOREAN ? "파일을 읽거나 쓸 수 없습니다: " : "Cannot read or write the file: ") + e);
    }
}
