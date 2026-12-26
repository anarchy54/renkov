package org.jkiss.dbeaver.model.sql.format;

/** Declaration of DBeaver's interface to compile against. Not part of the jar. */
public interface SQLFormatter {
    String format(String source, SQLFormatterConfiguration configuration);
}
