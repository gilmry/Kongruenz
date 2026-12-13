-- Story 4.5b — descente de 0002 : la séquence globale retirée, les entrées gardées.
ALTER TABLE audit_entrees DROP CONSTRAINT audit_entrees_sequence;
ALTER TABLE audit_entrees DROP COLUMN sequence;
