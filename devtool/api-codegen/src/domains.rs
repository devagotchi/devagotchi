//! Each domain's wire types, by the domain's name in `devagotchi_hub::engine::api::domains()`. A
//! domain gains a line here when it gains its typed API; its endpoints' `input` and
//! `output` must name types registered on that line.

use std::collections::BTreeMap;

/// Each registered type's JSON Schema, by the type's name.
pub type Schemas = BTreeMap<String, fn() -> schemars::Schema>;

/// One domain's registered types: for specta, which writes their TypeScript, and each one's
/// JSON Schema, which carries an action's field classes (`x-field-class`).
#[derive(Default)]
pub struct Registry {
    pub types: specta::Types,
    pub schemas: Schemas,
}

impl Registry {
    /// `T`, for its TypeScript and its JSON Schema both.
    pub fn register<T: specta::Type + schemars::JsonSchema>(mut self) -> Self {
        self.types = self.types.register::<T>();
        self.schemas
            .insert(T::schema_name().into_owned(), schema_of::<T>);
        self
    }
}

fn schema_of<T: schemars::JsonSchema>() -> schemars::Schema {
    schemars::schema_for!(T)
}

/// The types `domain`'s endpoints take and answer with; specta adds every type they reach.
pub fn registry(domain: &str) -> Result<Registry, String> {
    match domain {
        "client_catalog" => {
            Ok(Registry::default().register::<devagotchi_connectors::ConnectorsAnswer>())
        }
        "identity" => {
            use devagotchi_hub::engine::api::models::identity;
            Ok(Registry::default()
                .register::<identity::AuthorizeQuery>()
                // The one answer's types live with it (`identity::answer`).
                .register::<devagotchi_hub::engine::api::models::identity_answer::SessionAnswer>()
                .register::<identity::ConsentAnswer>()
                .register::<identity::MoveGuestPreview>()
                .register::<identity::MoveGuestConfirm>()
                .register::<identity::MoveGuestReceipt>()
                .register::<identity::ConnectedApps>()
                .register::<identity::AppScopesSet>()
                .register::<identity::AppEnd>()
                .register::<identity::AppChanged>()
                .register::<identity::ProfileAnswer>()
                .register::<identity::ProfileSet>()
                .register::<identity::UsernameQuery>()
                .register::<identity::UsernameAnswer>()
                .register::<identity::SecurityAnswer>()
                .register::<identity::SessionEnd>()
                .register::<identity::PasswordChange>()
                .register::<identity::ClaimAnswer>()
                .register::<identity::ClaimIn>()
                .register::<identity::ClaimMailed>()
                .register::<identity::OperatorIn>()
                .register::<identity::PersonIn>()
                .register::<identity::AccountMade>()
                .register::<identity::SignUpAnswer>()
                .register::<identity::SignUpIn>()
                .register::<identity::InviteCheckIn>()
                .register::<identity::InviteCheck>()
                .register::<identity::InviteTaken>()
                .register::<identity::BuiltinAnswer>()
                .register::<identity::PropagationAnswer>()
                .register::<identity::PropagationSet>()
                .register::<identity::ResetAnswer>()
                .register::<identity::ResetAsk>()
                .register::<identity::ResetAsked>()
                .register::<identity::ResetSet>()
                .register::<identity::ResetDone>()
                .register::<identity::WelcomeIn>()
                .register::<identity::WelcomeCheck>()
                .register::<identity::WelcomeSet>()
                .register::<identity::WelcomeDone>()
                // Which fields each kind of account is asked (`identity::profile::fields`).
                .register::<identity::FieldsAnswer>()
                .register::<identity::FieldsSet>())
        }
        "ops" => {
            use devagotchi_hub::engine::api::models::ops;
            Ok(Registry::default()
                .register::<ops::TokensQuery>()
                .register::<ops::TokensAnswer>()
                .register::<ops::ToolListsAnswer>()
                .register::<ops::CallQuery>()
                .register::<ops::CallDetail>()
                .register::<ops::DevStats>()
                .register::<ops::DevStatsSet>()
                .register::<ops::DiagnosticsExport>()
                .register::<ops::DiagnosticsMade>()
                // Activity's types live with its display rules (`ops::analytics::display`).
                .register::<devagotchi_hub::engine::api::models::insights::InsightsQuery>()
                .register::<devagotchi_hub::engine::api::models::insights::InsightsAnswer>()
                // Installs' types live with the reports they add up (`ops::telemetry::installs`).
                .register::<devagotchi_hub::engine::api::models::installs::InstallsQuery>()
                .register::<devagotchi_hub::engine::api::models::installs::InstallsAnswer>()
                .register::<devagotchi_hub::engine::api::models::telemetry::InstallId>())
        }
        "observe" => {
            use devagotchi_hub::engine::api::models::{
                observe_errors, observe_levels, observe_measure, observe_traces,
            };
            Ok(Registry::default()
                .register::<observe_measure::HealthQuery>()
                .register::<observe_measure::HealthAnswer>()
                .register::<observe_errors::ErrorsQuery>()
                .register::<observe_errors::ErrorsAnswer>()
                .register::<observe_traces::RequestQuery>()
                .register::<observe_traces::RequestAnswer>()
                .register::<observe_levels::LevelsAnswer>()
                .register::<observe_levels::AdvancedSet>()
                .register::<observe_levels::DebugSet>()
                .register::<observe_levels::LevelChanged>())
        }
        "machines" => {
            use devagotchi_hub::engine::api::models::machines;
            Ok(Registry::default()
                .register::<machines::MachinesAnswer>()
                .register::<machines::MachinesWaiting>()
                .register::<machines::MachineApprove>()
                .register::<machines::MachineAdd>()
                .register::<machines::MachineAdded>()
                .register::<machines::MachineReadyQuery>()
                .register::<machines::MachineReady>())
        }
        "connections" => {
            use devagotchi_hub::engine::api::models::connections;
            Ok(Registry::default()
                .register::<connections::ConnectionsAnswer>()
                .register::<connections::ConnectionAdd>()
                .register::<connections::ConnectionRemove>()
                .register::<connections::ConnectionsChanged>()
                .register::<connections::CallIn>()
                .register::<connections::CallAnswer>())
        }
        "providers" => {
            use devagotchi_hub::engine::api::models::providers;
            Ok(Registry::default()
                .register::<providers::ProvidersAnswer>()
                .register::<providers::ProviderConnect>()
                .register::<providers::ProviderAccountRef>()
                .register::<providers::ProvidersChanged>())
        }
        "settings" => {
            use devagotchi_hub::engine::api::models::settings;
            Ok(Registry::default()
                .register::<settings::SettingsAnswer>()
                .register::<settings::SettingsSave>()
                .register::<settings::SettingsSaved>())
        }
        "agenticff" => {
            use devagotchi_hub::engine::api::models::agenticff;
            Ok(Registry::default()
                .register::<agenticff::BoardsAnswer>()
                .register::<agenticff::BoardRef>()
                .register::<agenticff::BoardAnswer>()
                .register::<agenticff::TicketRef>()
                .register::<agenticff::TicketAnswer>()
                .register::<agenticff::NoteAdd>()
                .register::<agenticff::TicketChange>()
                .register::<agenticff::ApprovalsAnswer>()
                .register::<agenticff::ApprovalDecide>()
                .register::<agenticff::StandingRevoke>())
        }
        "dns" => {
            use devagotchi_hub::engine::api::models::{dns, dns_domain};
            Ok(Registry::default()
                .register::<dns::DnsAnswer>()
                .register::<dns::DnsFix>()
                .register::<dns::DnsFixed>()
                // Its domain sub-domain's: the domain understood.
                .register::<dns_domain::DomainAnswer>())
        }
        "hosts" => {
            use devagotchi_hub::engine::api::models::hosts;
            Ok(Registry::default()
                .register::<hosts::HostsAnswer>()
                .register::<hosts::HostAdd>()
                .register::<hosts::HostNamed>()
                .register::<hosts::HostsChanged>())
        }
        "updates" => {
            use devagotchi_hub::engine::api::models::updates;
            Ok(Registry::default()
                .register::<updates::UpdatesAnswer>()
                .register::<updates::UpdatesSet>()
                .register::<updates::UpdatesAct>())
        }
        "notify" => {
            use devagotchi_hub::engine::api::models::{notify, notify_mail, notify_mail_records};
            Ok(Registry::default()
                .register::<notify::PushAnswer>()
                .register::<notify::PushSubscribe>()
                .register::<notify::PushUnsubscribe>()
                .register::<notify::PushTested>()
                // Its mail sub-domain's (Cloud Admin › Settings › Email).
                .register::<notify_mail::MailAnswer>()
                .register::<notify_mail::MailSave>()
                .register::<notify_mail::MailSaved>()
                .register::<notify_mail::MailTest>()
                .register::<notify_mail::MailTested>()
                .register::<notify_mail_records::MailRecordsAnswer>()
                .register::<notify_mail_records::MailRecordsSet>()
                .register::<notify_mail_records::MailRecordsSetAnswer>())
        }
        "knowledge" => {
            use devagotchi_hub::engine::api::models::knowledge;
            Ok(Registry::default().register::<knowledge::KnowledgeAnswer>())
        }
        "input" => {
            use devagotchi_hub::engine::api::models::input;
            Ok(Registry::default()
                .register::<input::InputQuery>()
                .register::<input::InputRequest>()
                .register::<input::InputSubmit>()
                .register::<input::InputAnswered>()
                .register::<input::AsksAnswer>())
        }
        "feedback" => {
            use devagotchi_hub::engine::api::models::{feedback, feedback_requests};
            Ok(Registry::default()
                .register::<feedback::FeedbackDraft>()
                .register::<feedback_requests::RequestsAnswer>()
                .register::<feedback_requests::RequestAnswer>()
                .register::<feedback_requests::RequestClose>()
                .register::<feedback_requests::RequestsChanged>())
        }
        "authz" => {
            use devagotchi_hub::engine::api::models::authz;
            Ok(Registry::default()
                .register::<devagotchi_hub::engine::api::models::authz_roles::RolesAnswer>()
                .register::<devagotchi_hub::engine::api::models::authz_roles::RoleMake>()
                .register::<devagotchi_hub::engine::api::models::authz_roles::RoleEdit>()
                .register::<devagotchi_hub::engine::api::models::authz_roles::RoleDelete>()
                .register::<authz::StaffAnswer>()
                .register::<authz::GrantIn>()
                .register::<authz::RevokeIn>())
        }
        "tenancy" => {
            use devagotchi_hub::engine::api::models::tenancy;
            Ok(Registry::default()
                .register::<tenancy::UsageQuery>()
                .register::<tenancy::UsageAnswer>()
                .register::<tenancy::ConsoleAnswer>()
                .register::<tenancy::AdmitIn>()
                .register::<tenancy::PlanSet>()
                .register::<tenancy::SignUpSet>()
                .register::<tenancy::PlansAnswer>()
                .register::<tenancy::PlansSet>()
                .register::<tenancy::ServiceAnswer>()
                .register::<tenancy::RoleLinkIn>()
                .register::<tenancy::RoleLinkMade>()
                .register::<tenancy::AddressAnswer>()
                .register::<tenancy::AddressChanged>()
                .register::<tenancy::UsernameTake>()
                .register::<tenancy::DomainAdd>()
                .register::<tenancy::DomainNamed>()
                .register::<tenancy::DomainSet>()
                .register::<tenancy::InvitesAnswer>()
                .register::<tenancy::InviteMake>()
                .register::<tenancy::InviteMade>()
                .register::<tenancy::InviteRevoke>()
                .register::<tenancy::InviteMessage>()
                .register::<tenancy::InviteAddressIn>()
                .register::<tenancy::InviteAddress>()
                .register::<tenancy::CustomerForm>()
                .register::<tenancy::CustomerMake>()
                .register::<tenancy::CustomerMade>()
                .register::<tenancy::WelcomeSend>()
                .register::<tenancy::WelcomeSent>()
                .register::<tenancy::CustomerQuery>()
                .register::<tenancy::CustomerAnswer>()
                .register::<tenancy::CustomerSuspend>()
                .register::<tenancy::CustomerResume>()
                .register::<tenancy::NoteAdd>()
                .register::<tenancy::NoteDelete>()
                .register::<tenancy::NotesAnswer>())
        }
        "content" => {
            use devagotchi_hub::engine::api::models::{content, content_editor};
            Ok(Registry::default()
                .register::<content::ContentAnswer>()
                .register::<content::ContentSave>()
                .register::<content::ContentPublish>()
                .register::<content::ContentRef>()
                .register::<content::ContentChanged>()
                .register::<content_editor::ContentDraft>()
                .register::<content_editor::ContentPreview>()
                .register::<content_editor::VideoProps>())
        }
        "site" => {
            use devagotchi_hub::engine::api::models::site;
            Ok(Registry::default()
                .register::<site::SitePagesAnswer>()
                .register::<site::SitePageSave>()
                .register::<site::SitePageRef>()
                .register::<site::SitePageChanged>()
                .register::<site::SiteSearchAnswer>()
                .register::<site::SiteVerificationSet>()
                .register::<site::SiteSearchChanged>())
        }
        "flags" => {
            use devagotchi_hub::engine::api::models::flags;
            Ok(Registry::default()
                .register::<flags::FlagsAnswer>()
                .register::<flags::FlagSet>()
                .register::<flags::FlagChanged>())
        }
        "events" => {
            use devagotchi_hub::engine::api::models::events;
            Ok(Registry::default()
                .register::<events::EventsListQuery>()
                .register::<events::EventsListAnswer>())
        }
        "modules" => {
            use devagotchi_hub::engine::api::models::modules;
            Ok(Registry::default().register::<modules::ModulesAnswer>())
        }
        "database" => {
            use devagotchi_hub::engine::api::models::database;
            Ok(Registry::default()
                .register::<database::DatabaseAnswer>()
                .register::<database::VaultAnswer>())
        }
        other => Err(format!(
            "the hub lists the domain `{other}`, but devtool/api-codegen/src/domains.rs has no \
             types for it: add a line registering its model's wire types"
        )),
    }
}
