PRAGMA journal_mode=WAL;

-- Caregivers (app users / authenticated accounts)
CREATE TABLE IF NOT EXISTS caregivers (
    id            TEXT PRIMARY KEY NOT NULL,
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name     TEXT NOT NULL,
    created_at    TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Patients being tracked
CREATE TABLE IF NOT EXISTS patients (
    id            TEXT PRIMARY KEY NOT NULL,
    full_name     TEXT NOT NULL,
    date_of_birth TEXT,                         -- ISO 8601 date string, nullable
    created_at    TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Many-to-many: a patient can have multiple caregivers, a caregiver can track multiple patients
CREATE TABLE IF NOT EXISTS caregiver_patients (
    caregiver_id TEXT NOT NULL REFERENCES caregivers(id) ON DELETE CASCADE,
    patient_id   TEXT NOT NULL REFERENCES patients(id)  ON DELETE CASCADE,
    linked_at    TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (caregiver_id, patient_id)
);

-- Symptom logs: each entry belongs to a patient and is authored by a caregiver
CREATE TABLE IF NOT EXISTS symptom_logs (
    id           TEXT PRIMARY KEY NOT NULL,
    patient_id   TEXT NOT NULL REFERENCES patients(id)   ON DELETE CASCADE,
    caregiver_id TEXT NOT NULL REFERENCES caregivers(id) ON DELETE CASCADE,
    symptom      TEXT NOT NULL,
    severity     INTEGER NOT NULL CHECK (severity BETWEEN 1 AND 10),
    notes        TEXT,
    logged_at    TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_symptom_logs_caregiver ON symptom_logs(caregiver_id, logged_at DESC);
CREATE INDEX IF NOT EXISTS idx_symptom_logs_patient   ON symptom_logs(patient_id,   logged_at DESC);
CREATE INDEX IF NOT EXISTS idx_caregiver_patients_cg  ON caregiver_patients(caregiver_id);
CREATE INDEX IF NOT EXISTS idx_caregiver_patients_pt  ON caregiver_patients(patient_id);
