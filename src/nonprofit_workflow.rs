use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NonprofitMessagePlan {
    pub user_id: String,
    pub user_email: String,
    pub user_name: String,
    pub bucket: String,
    pub receipt_template: String,
    pub volunteer_reminder_template: String,
    pub campaign_report_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NonprofitInput {
    pub user_id: String,
    pub donation_cents: u64,
    pub volunteer_shift_id: String,
    pub campaign_id: String,
}

pub fn build_message_plan(
    input: &NonprofitInput,
    user_email: String,
    user_name: String,
    bucket: &str,
) -> NonprofitMessagePlan {
    let (receipt_template, volunteer_reminder_template, campaign_report_format) = match bucket {
        "variant_b" => (
            "receipt_with_program_breakdown".to_string(),
            "reminder_with_checklist".to_string(),
            "weekly_report_with_outcomes".to_string(),
        ),
        _ => (
            "receipt_standard".to_string(),
            "reminder_standard".to_string(),
            "weekly_report_standard".to_string(),
        ),
    };

    let _ = input;

    NonprofitMessagePlan {
        user_id: input.user_id.clone(),
        user_email,
        user_name,
        bucket: bucket.to_string(),
        receipt_template,
        volunteer_reminder_template,
        campaign_report_format,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_b_changes_all_three_nonprofit_outputs() {
        let input = NonprofitInput {
            user_id: "user_42".to_string(),
            donation_cents: 2_500,
            volunteer_shift_id: "shift_morning".to_string(),
            campaign_id: "spring-drive".to_string(),
        };

        let plan = build_message_plan(
            &input,
            "ops@example.org".to_string(),
            "Jordan".to_string(),
            "variant_b",
        );

        assert_eq!(plan.receipt_template, "receipt_with_program_breakdown");
        assert_eq!(plan.volunteer_reminder_template, "reminder_with_checklist");
        assert_eq!(plan.campaign_report_format, "weekly_report_with_outcomes");
        assert_eq!(plan.bucket, "variant_b");
    }
}
