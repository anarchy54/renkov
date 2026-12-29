package renkov;

import org.eclipse.core.runtime.IAdapterFactory;
import org.jkiss.dbeaver.ui.editors.sql.preferences.format.SQLFormatterConfigurator;

/** Gives DBeaver the settings of the formatter, see plugin.xml. */
public class SettingsFactory implements IAdapterFactory {
    @Override
    public <T> T getAdapter(Object formatter, Class<T> type) {
        return type == SQLFormatterConfigurator.class ? type.cast(new SettingsPage()) : null;
    }

    @Override
    public Class<?>[] getAdapterList() {
        return new Class<?>[] {SQLFormatterConfigurator.class};
    }
}
