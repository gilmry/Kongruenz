//! La table des actes d'un associé sur une proposition : **le** seul point où vivent les règles
//! « second acte » du domaine (architecture § 1 ; FR-011, FR-012).
//!
//! Une voix par associé : chaque associé a au plus une position courante sur une proposition
//! (consentement, ou objection avec son motif). La table dit, pour la position courante et
//! l'acte reçu, si l'acte s'enregistre (un nouveau fait) ou reste sans effet.
//!
//! Statut des lignes :
//! - `Exigence` : écrite au PRD (FR-011 : un second consentement n'a pas de second effet) ;
//! - `Hypothese` : `[hypothèse à valider en phase B]` (FR-012 : « le dernier acte l'emporte, ou
//!   l'objection doit être levée explicitement »). Retenu : le dernier acte l'emporte, seule
//!   option constructible sans nouvelle commande au contrat (attente-associe, B-3).
//!
//! Changer une règle, c'est changer une ligne de cette table, et rien d'autre.

/// Motif d'une objection : liste fermée (FR-012).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MotifObjection {
    Alterite,
    Reversibilite,
    Doctrine,
}

/// Position courante d'un associé sur une proposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    Consentement,
    Objection(MotifObjection),
}

/// La situation d'un associé, vue depuis l'acte reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Situation {
    /// L'associé n'a encore rien dit.
    Silence,
    /// Il a consenti.
    AConsenti,
    /// Il a objecté pour le motif de l'acte reçu.
    AObjecteMemeMotif,
    /// Il a objecté pour un autre motif que celui de l'acte reçu.
    AObjecteAutreMotif,
}

/// L'acte reçu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Acte {
    Consentir,
    Objecter,
}

/// L'effet d'un acte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effet {
    /// Un nouveau fait est produit ; il devient la position courante de l'associé.
    Enregistrer,
    /// Aucun fait : la position courante tient déjà cet acte.
    SansEffet,
}

/// D'où vient une ligne de la table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Statut {
    /// Écrite au PRD.
    Exigence(&'static str),
    /// `[hypothèse à valider en phase B]`.
    Hypothese,
}

/// La table, exhaustive : une ligne par (situation, acte).
pub const TABLE_DES_ACTES: [(Situation, Acte, Effet, Statut); 8] = [
    (
        Situation::Silence,
        Acte::Consentir,
        Effet::Enregistrer,
        Statut::Exigence("FR-011"),
    ),
    (
        Situation::Silence,
        Acte::Objecter,
        Effet::Enregistrer,
        Statut::Exigence("FR-012"),
    ),
    (
        Situation::AConsenti,
        Acte::Consentir,
        Effet::SansEffet,
        Statut::Exigence("FR-011"),
    ),
    // Hypothèse : le dernier acte l'emporte, un associé qui a consenti peut objecter.
    (
        Situation::AConsenti,
        Acte::Objecter,
        Effet::Enregistrer,
        Statut::Hypothese,
    ),
    // Hypothèse : le dernier acte l'emporte, un consentement remplace l'objection.
    (
        Situation::AObjecteMemeMotif,
        Acte::Consentir,
        Effet::Enregistrer,
        Statut::Hypothese,
    ),
    (
        Situation::AObjecteAutreMotif,
        Acte::Consentir,
        Effet::Enregistrer,
        Statut::Hypothese,
    ),
    // Hypothèse : la même objection répétée ne dit rien de plus.
    (
        Situation::AObjecteMemeMotif,
        Acte::Objecter,
        Effet::SansEffet,
        Statut::Hypothese,
    ),
    // Hypothèse : une objection d'un autre motif remplace la précédente.
    (
        Situation::AObjecteAutreMotif,
        Acte::Objecter,
        Effet::Enregistrer,
        Statut::Hypothese,
    ),
];

/// La situation d'un associé de position `courante` face à `acte` (motif de l'objection reçue,
/// s'il y en a une).
#[must_use]
pub fn situation(courante: Option<Position>, recu: Option<MotifObjection>) -> Situation {
    match (courante, recu) {
        (None, _) => Situation::Silence,
        (Some(Position::Consentement), _) => Situation::AConsenti,
        (Some(Position::Objection(m)), Some(r)) if m == r => Situation::AObjecteMemeMotif,
        (Some(Position::Objection(_)), _) => Situation::AObjecteAutreMotif,
    }
}

/// L'effet de `acte` dans `situation`, lu dans la table.
#[must_use]
pub fn effet(situation: Situation, acte: Acte) -> Effet {
    TABLE_DES_ACTES
        .iter()
        .find(|(s, a, _, _)| *s == situation && *a == acte)
        // La table est exhaustive (testé) : l'absence ne peut pas arriver ; on refuse alors
        // d'enregistrer plutôt que de paniquer.
        .map_or(Effet::SansEffet, |(_, _, e, _)| *e)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITUATIONS: [Situation; 4] = [
        Situation::Silence,
        Situation::AConsenti,
        Situation::AObjecteMemeMotif,
        Situation::AObjecteAutreMotif,
    ];

    // @edge — la table est une fonction exhaustive : une et une seule ligne par (situation, acte).
    #[test]
    fn la_table_est_exhaustive_et_sans_doublon() {
        for s in SITUATIONS {
            for a in [Acte::Consentir, Acte::Objecter] {
                let n = TABLE_DES_ACTES
                    .iter()
                    .filter(|(ts, ta, _, _)| *ts == s && *ta == a)
                    .count();
                assert_eq!(n, 1, "{s:?} × {a:?}");
            }
        }
        assert_eq!(TABLE_DES_ACTES.len(), 8);
    }

    // @edge — FR-011 : un second consentement est sans effet ; c'est une exigence, pas une
    // hypothèse.
    #[test]
    fn second_consentement_sans_effet() {
        assert_eq!(
            effet(Situation::AConsenti, Acte::Consentir),
            Effet::SansEffet
        );
        assert!(TABLE_DES_ACTES.contains(&(
            Situation::AConsenti,
            Acte::Consentir,
            Effet::SansEffet,
            Statut::Exigence("FR-011"),
        )));
    }

    // @edge — objection puis consentement : hypothèse marquée, le dernier acte l'emporte.
    #[test]
    fn objection_puis_consentement_est_une_hypothese_marquee() {
        for s in [Situation::AObjecteMemeMotif, Situation::AObjecteAutreMotif] {
            assert_eq!(effet(s, Acte::Consentir), Effet::Enregistrer);
            assert!(TABLE_DES_ACTES.contains(&(
                s,
                Acte::Consentir,
                Effet::Enregistrer,
                Statut::Hypothese
            )));
        }
    }

    // @happy — le premier acte s'enregistre toujours.
    #[test]
    fn premier_acte_enregistre() {
        assert_eq!(
            effet(Situation::Silence, Acte::Consentir),
            Effet::Enregistrer
        );
        assert_eq!(
            effet(Situation::Silence, Acte::Objecter),
            Effet::Enregistrer
        );
    }

    // @edge — situation lue depuis la position courante et le motif reçu.
    #[test]
    fn situation_depuis_la_position() {
        use MotifObjection as M;
        assert_eq!(situation(None, None), Situation::Silence);
        assert_eq!(
            situation(Some(Position::Consentement), Some(M::Doctrine)),
            Situation::AConsenti
        );
        let objection = Some(Position::Objection(M::Alterite));
        assert_eq!(
            situation(objection, Some(M::Alterite)),
            Situation::AObjecteMemeMotif
        );
        assert_eq!(
            situation(objection, Some(M::Doctrine)),
            Situation::AObjecteAutreMotif
        );
        assert_eq!(situation(objection, None), Situation::AObjecteAutreMotif);
    }
}
