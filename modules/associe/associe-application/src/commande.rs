//! Une commande reçue : l'enveloppe construite à l'entrée et la charge fermée du contrat.
//!
//! L'adaptateur d'entrée (HTTP, story 2.3) vérifie le jeton, dépose l'habilitation sous son `jti`
//! (ADR-012), puis construit la commande par [`CommandeRecue::depuis_contrat`]. Seul le `jti`
//! entre dans l'enveloppe ; le jeton et ses droits n'y entrent jamais.

use kongruenz_contrat as contrat;
use kongruenz_kernel::enveloppe::{
    ActeurId, Enveloppe, JetonId, MessageId, NatureActeur, Role, TraceId,
};
use kongruenz_kernel::event_store::Version;
use kongruenz_kernel::time::OccurredAt;
use uuid::Uuid;

use crate::ErreurCommande;

/// Qui émet la commande, tel que l'a établi la vérification du jeton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emetteur {
    pub acteur: ActeurId,
    pub nature: NatureActeur,
    pub role: Role,
    pub jeton_id: JetonId,
}

/// Une commande prête à traiter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandeRecue {
    pub enveloppe: Enveloppe,
    pub charge: contrat::Charge,
}

/// L'identifiant de l'objet que vise une charge.
#[must_use]
pub const fn objet_vise(charge: &contrat::Charge) -> &contrat::IdUuid {
    match charge {
        contrat::Charge::Proposer(c) => &c.proposition_id,
        contrat::Charge::Consentir(c) => &c.proposition_id,
        contrat::Charge::Objecter(c) => &c.proposition_id,
        contrat::Charge::Signaler(c) => &c.conflit_id,
        contrat::Charge::DeciderEscalade(c) => &c.conflit_id,
        contrat::Charge::Demander(c) => &c.demande_id,
        contrat::Charge::Autoriser(c) => &c.demande_id,
        contrat::Charge::ConstaterApplication(c) => &c.demande_id,
        contrat::Charge::ConstaterEchec(c) => &c.demande_id,
        contrat::Charge::ProposerConstitution(c) => &c.entite_id,
        contrat::Charge::ConsentirConstitution(c) => &c.entite_id,
        contrat::Charge::AdmettreMembre(c) => &c.entite_id,
        contrat::Charge::RetirerMembre(c) => &c.entite_id,
        contrat::Charge::OuvrirMandat(c) => &c.entite_id,
        contrat::Charge::CloreMandat(c) => &c.entite_id,
        contrat::Charge::ReecrireForme(c) => &c.entite_id,
        contrat::Charge::DurcirPlafond(c) => &c.entite_id,
        contrat::Charge::ProposerDecision(c) => &c.entite_id,
        contrat::Charge::Voter(c) => &c.entite_id,
        contrat::Charge::ConstaterResultat(c) => &c.entite_id,
    }
}

/// Un UUID du contrat, relu.
///
/// # Errors
/// [`ErreurCommande::SchemaInvalide`] si le texte n'est pas un UUID (le contrat ne contrôle que
/// sa forme).
pub fn uuid(id: &contrat::IdUuid) -> Result<Uuid, ErreurCommande> {
    Uuid::parse_str(id.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)
}

impl CommandeRecue {
    /// Construit l'enveloppe d'une commande du contrat.
    ///
    /// `agregat_version` d'une commande vaut 0 : la commande ne connaît pas la version de
    /// l'objet, le fait qui en résulte la fixe `[à confirmer, attente-associe B-5]`. La trace
    /// reçue est gardée ; sans trace, `trace_par_defaut` est prise.
    ///
    /// # Errors
    /// [`ErreurCommande::SchemaInvalide`] (identifiant illisible),
    /// [`ErreurCommande::PasUneCommande`] (type d'un vocabulaire d'événements).
    pub fn depuis_contrat(
        c: contrat::Commande,
        emetteur: Emetteur,
        maintenant: OccurredAt,
        trace_par_defaut: TraceId,
    ) -> Result<Self, ErreurCommande> {
        let vocabulaire = c.type_message.vocabulaire();
        let noyau_vocabulaire: kongruenz_kernel::enveloppe::Vocabulaire = vocabulaire.into();
        if !noyau_vocabulaire.est_commande() {
            return Err(ErreurCommande::PasUneCommande);
        }
        let trace = match &c.trace_id {
            Some(t) => TraceId::try_from(t.as_str()).map_err(|_| ErreurCommande::SchemaInvalide)?,
            None => trace_par_defaut,
        };
        let mut constructeur = Enveloppe::constructeur()
            .message_id(MessageId(uuid(&c.message_id)?))
            .type_message(
                c.type_message
                    .vers_noyau(c.version)
                    .map_err(|_| ErreurCommande::SchemaInvalide)?,
            )
            .vocabulaire(noyau_vocabulaire)
            .survenu_le(maintenant)
            .agregat_id(uuid(objet_vise(&c.charge))?)
            .agregat_version(Version::INITIAL)
            .acteur(emetteur.acteur)
            .nature_acteur(emetteur.nature)
            .role(emetteur.role)
            .jeton_id(emetteur.jeton_id)
            .trace_id(trace);
        if let Some(cause) = &c.cause {
            constructeur = constructeur.cause(MessageId(uuid(cause)?));
        }
        let enveloppe = constructeur
            .construire()
            .map_err(|_| ErreurCommande::SchemaInvalide)?;
        Ok(Self {
            enveloppe,
            charge: c.charge,
        })
    }
}
