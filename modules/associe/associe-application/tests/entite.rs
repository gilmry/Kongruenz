//! TE-E07 (story E1.1 ; FR-E30) : les faits de l'OS d'entité partagent le magasin d'audit ; la vue
//! de l'associé les ignore, sans les compter comme refusés, et l'état de ses chaînes
//! (`PageFaits.chaine`) garde son sens : celui des flux de l'associé. Données fictives.
//!
//! Aucune dépendance vers l'entité (gate `verify`, V7) : ses faits sont scellés ici sur le contrat.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "cible de test : un échec est l'échec voulu"
)]

mod commun;

use std::sync::Arc;

use associe_application::JournalAudit;
use associe_application::lecture::{Projection, RefusProjection};
use commun::*;
use kongruenz_contrat as contrat;
use kongruenz_contrat::{FluxType, ResultatChaine};
use kongruenz_kernel::audit::{EntreeAudit, sceller};
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, Segment, TraceId,
};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::faits::MessageTraite;
use serde_json::json;
use uuid::Uuid;

/// L'enveloppe du fait de type `t` qui suit `derniere` au flux `e` ; `agregat` remplace celui du
/// type (`entite`) pour nommer un flux que le contrat ne connaît pas.
fn enveloppe(
    t: contrat::TypeMessage,
    agregat: &str,
    e: Uuid,
    derniere: Option<&EntreeAudit>,
) -> Enveloppe {
    let mut type_ = t
        .vers_noyau(contrat::vocabulaires::VERSION_COURANTE)
        .unwrap();
    type_.agregat = Segment::try_from(agregat).unwrap();
    Enveloppe::constructeur()
        .message_id(MessageId::new())
        .type_message(type_)
        .vocabulaire(t.vocabulaire().into())
        .survenu_le(maintenant())
        .agregat_id(e)
        .agregat_version(
            derniere
                .map_or(Version::INITIAL, EntreeAudit::version)
                .next(),
        )
        .acteur(ActeurId::try_from("sujet-fictif-1").unwrap())
        .nature_acteur(NatureActeur::Personne)
        .role(Role::try_from("associe").unwrap())
        .jeton_id(JetonId::try_from("jti-fictif-entite").unwrap())
        .trace_id(TraceId::try_from("4bf92f3577b34da6a3ce929d0e0e4736").unwrap())
        .cause(MessageId::new())
        .construire()
        .unwrap()
}

/// Scelle et ajoute au journal les deux premiers faits d'une entité fictive à deux fondateurs ;
/// rend leurs séquences et leurs entrées.
async fn constituer(b: &Banc, e: Uuid) -> Vec<(u64, EntreeAudit)> {
    let proposee = json!({
        "entite_id": e.to_string(),
        "forme": { "pays": "be", "type": "asbl" },
        "plafond": 3,
        "fondateurs": ["sujet-fictif-1", "sujet-fictif-2"],
        "organes": { "assemblee_generale": id().to_string(),
                     "organe_administration": id().to_string() },
        "organe_designe": "organe_administration",
        "qualites": [id().to_string(), id().to_string()],
        "administrateurs_initiaux": []
    });
    let consentie = json!({ "entite_id": e.to_string(), "consentement": "consentir_constitution" });
    let mut ecrites: Vec<(u64, EntreeAudit)> = Vec::new();
    for (t, charge) in [
        (contrat::TypeMessage::EntiteConstitutionProposee, proposee),
        (contrat::TypeMessage::EntiteConstitutionConsentie, consentie),
    ] {
        let derniere = ecrites.last().map(|(_, x)| x);
        let env = enveloppe(t, "entite", e, derniere);
        let charge: contrat::Charge = serde_json::from_value(charge).unwrap();
        let entree = sceller(derniere, env, &charge, b.signataire.as_ref())
            .await
            .unwrap();
        // La vue ne lit que les faits : ce que l'entité garde de ses messages n'est jamais relu ici.
        let traite = MessageTraite {
            message_id: MessageId::new(),
            resultat: Vec::new(),
        };
        let sequence = b.journal.ajouter(entree.clone(), traite).await.unwrap();
        ecrites.push((sequence, entree));
    }
    ecrites
}

// @edge — FR-E30 : au fil de l'eau comme à la reconstruction : un fait d'entité n'est ni appliqué, ni
// compté comme refus, ni servi ; les faits de l'associé, avant et après, le sont toujours.
#[tokio::test]
async fn faits_de_l_entite_ignores_par_la_vue_de_l_associe() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    for (sequence, entree) in constituer(&b, id()).await {
        assert_eq!(b.projection.appliquer(sequence, &entree), Ok(()));
    }
    b.executer(consentir(id(), p), &a1).await.unwrap();

    let signataire = b.signataire.clone();
    let neuve = Projection::new(Arc::new(move || signataire.trousseau()));
    neuve.reconstruire(b.journal.as_ref()).await.unwrap();
    for (vue, cas) in [(b.projection.as_ref(), "au fil"), (&neuve, "reconstruite")] {
        assert_eq!(vue.refus(), 0, "{cas}");
        let (faits, _) = vue.faits(0, 200);
        let flux: Vec<_> = faits.iter().map(|f| f.flux_type).collect();
        assert_eq!(flux, [FluxType::Rfc, FluxType::Rfc], "{cas}");
    }
}

// @edge — FR-E30 : seuls les flux connus d'un autre module sont écartés. Un flux que le contrat ne
// connaît pas, fût-il au nom de l'entité, reste refusé et compté. Non-régression, verte dès le
// rouge : c'est la borne du filtre à venir.
#[tokio::test]
async fn flux_inconnu_toujours_compte_comme_refus() {
    let b = Banc::avec_vue();
    for (rang, agregat) in [(1, "inconnu"), (2, "entites")] {
        let env = enveloppe(
            contrat::TypeMessage::EntiteConstitutionConsentie,
            agregat,
            id(),
            None,
        );
        let charge =
            json!({ "entite_id": id().to_string(), "consentement": "consentir_constitution" });
        let charge: contrat::Charge = serde_json::from_value(charge).unwrap();
        let entree = sceller(None, env, &charge, b.signataire.as_ref())
            .await
            .unwrap();
        assert_eq!(
            b.projection.appliquer(rang, &entree),
            Err(RefusProjection::Illisible)
        );
        assert_eq!(b.projection.refus(), rang);
    }
}

// @edge — FR-E30 : une chaîne d'entité rompue ne rend pas rompu l'état des chaînes de l'associé ; elle se
// lit rompue sur son propre flux. Une chaîne de l'associé rompue se voit toujours.
#[tokio::test]
async fn chaine_d_entite_rompue_sans_effet_sur_l_etat_de_l_associe() {
    let b = Banc::avec_vue();
    let a1 = b.emetteur(1, NatureActeur::Personne).await;
    let p = id();
    b.executer(proposer(id(), p), &a1).await.unwrap();
    let e = id();
    let sequence = constituer(&b, e).await[1].0;
    let etat = async || {
        let page = b.lecture.page_faits(None, None).await.unwrap();
        page.chaine.resultat
    };
    assert_eq!(etat().await, ResultatChaine::Intacte);
    assert!(
        b.journal
            .retoucher_en_base(sequence, |x| x.charge.push(b' '))
    );
    let v = b.lecture.verifier_flux(FluxType::Entite, e).await.unwrap();
    assert_eq!(v.resultat, ResultatChaine::Rompue);
    assert_eq!(etat().await, ResultatChaine::Intacte);

    // La première entrée du journal est la proposition de l'associé.
    assert!(b.journal.retoucher_en_base(1, |x| x.charge.push(b' ')));
    assert_eq!(etat().await, ResultatChaine::Rompue);
}
