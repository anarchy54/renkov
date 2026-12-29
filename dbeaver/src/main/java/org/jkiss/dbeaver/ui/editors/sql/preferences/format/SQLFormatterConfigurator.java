package org.jkiss.dbeaver.ui.editors.sql.preferences.format;

import org.jkiss.dbeaver.model.preferences.DBPPreferenceStore;
import org.jkiss.dbeaver.model.sql.registry.SQLFormatterDescriptor;

/** Declaration of DBeaver's type to compile against. Not part of the jar. */
public interface SQLFormatterConfigurator {
    void configure(SQLFormatterDescriptor formatterDescriptor, Runnable changeListener);

    void loadSettings(DBPPreferenceStore preferenceStore, boolean useDefaults);

    void saveSettings(DBPPreferenceStore preferenceStore);

    void resetSettings(DBPPreferenceStore preferenceStore);
}
