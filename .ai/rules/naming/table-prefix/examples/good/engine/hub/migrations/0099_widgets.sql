CREATE TABLE devagotchi.catalog_widgets (id TEXT PRIMARY KEY);
CREATE TABLE devagotchi.widgets (id TEXT PRIMARY KEY);
ALTER TABLE devagotchi.widgets RENAME TO catalog_widget_parts;
