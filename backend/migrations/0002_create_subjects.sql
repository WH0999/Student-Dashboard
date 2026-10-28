CREATE TABLE subjects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    course_id TEXT NOT NULL,
    name TEXT NOT NULL COLLATE NOCASE,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT uq_subject_course_name
        UNIQUE (course_id, name),

    CONSTRAINT ck_subject_name
        CHECK (length(trim(name)) > 0),

    CONSTRAINT ck_subject_course
        CHECK (length(trim(course_id)) > 0)
);

CREATE TABLE subject_lecturers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject_id INTEGER NOT NULL,
    name TEXT NOT NULL COLLATE NOCASE,

    CONSTRAINT fk_lecturer_subject
        FOREIGN KEY (subject_id)
        REFERENCES subjects(id)
        ON DELETE CASCADE,

    CONSTRAINT uq_subject_lecturer
        UNIQUE (subject_id, name),

    CONSTRAINT ck_lecturer_name
        CHECK (length(trim(name)) > 0)
);

CREATE TABLE subject_links (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject_id INTEGER NOT NULL,
    profile_id INTEGER NOT NULL,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT fk_link_subject
        FOREIGN KEY (subject_id)
        REFERENCES subjects(id)
        ON DELETE CASCADE,

    CONSTRAINT fk_link_profile
        FOREIGN KEY (profile_id)
        REFERENCES profiles(id)
        ON DELETE CASCADE,

    CONSTRAINT ck_link_title
        CHECK (length(trim(title)) > 0),

    CONSTRAINT ck_link_url
        CHECK (length(trim(url)) > 0)
);

CREATE TABLE notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subject_id INTEGER NOT NULL,
    profile_id INTEGER NOT NULL,
    content_md TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT fk_note_subject
        FOREIGN KEY (subject_id)
        REFERENCES subjects(id)
        ON DELETE CASCADE,

    CONSTRAINT fk_note_profile
        FOREIGN KEY (profile_id)
        REFERENCES profiles(id)
        ON DELETE CASCADE,

    CONSTRAINT uq_note_profile_subject
        UNIQUE (profile_id, subject_id)
);

CREATE INDEX idx_subjects_course
    ON subjects(course_id);

CREATE INDEX idx_lecturers_subject
    ON subject_lecturers(subject_id);

CREATE INDEX idx_links_profile_subject
    ON subject_links(profile_id, subject_id);

CREATE INDEX idx_links_subject
    ON subject_links(subject_id);

CREATE INDEX idx_notes_subject
    ON notes(subject_id);
