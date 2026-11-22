use crate::infrai::{InfraiClient, InfraiError, MetricReportBody};
use crate::nonprofit_workflow::{build_message_plan, NonprofitInput, NonprofitMessagePlan};
use serde_json::json;
use std::fmt::{Display, Formatter};

pub struct ExperimentService {
    client: InfraiClient,
    flag_key: String,
}

#[derive(Debug)]
pub enum ServiceError {
    Infrai(InfraiError),
    InvalidFlagValue,
}

impl Display for ServiceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Infrai(err) => write!(f, "{err}"),
            Self::InvalidFlagValue => write!(f, "flag default_value must be a string bucket"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<InfraiError> for ServiceError {
    fn from(value: InfraiError) -> Self {
        Self::Infrai(value)
    }
}

impl ExperimentService {
    pub fn new(client: InfraiClient, flag_key: impl Into<String>) -> Self {
        Self {
            client,
            flag_key: flag_key.into(),
        }
    }

    pub async fn assign_and_report(
        &self,
        input: NonprofitInput,
    ) -> Result<NonprofitMessagePlan, ServiceError> {
        let infrai = self.client.infrai();
        let user = infrai.auth_user.get(&input.user_id).await?;
        let flag = infrai.flags.get_value(&self.flag_key).await?;

        let bucket = flag
            .default_value
            .as_str()
            .ok_or(ServiceError::InvalidFlagValue)?;

        let plan = build_message_plan(
            &input,
            user.email.unwrap_or_else(|| "unknown@example.org".to_string()),
            user.name.unwrap_or_else(|| "unknown".to_string()),
            bucket,
        );

        let report = MetricReportBody {
            name: "nonprofit_ab_assignment",
            value: 1.0,
            r#type: "counter",
            tags: json!({
                "user_id": plan.user_id,
                "bucket": plan.bucket,
                "campaign_id": input.campaign_id,
                "volunteer_shift_id": input.volunteer_shift_id,
                "donation_cents": input.donation_cents,
                "receipt_template": plan.receipt_template,
                "volunteer_reminder_template": plan.volunteer_reminder_template,
                "campaign_report_format": plan.campaign_report_format
            }),
        };

        infrai.metrics.report(&report).await?;
        Ok(plan)
    }
}
