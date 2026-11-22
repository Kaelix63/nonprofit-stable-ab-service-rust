use nonprofit_stable_ab_service_rust::experiment_service::ExperimentService;
use nonprofit_stable_ab_service_rust::infrai::InfraiClient;
use nonprofit_stable_ab_service_rust::nonprofit_workflow::NonprofitInput;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user_id = std::env::var("INFRAI_USER_ID")
        .map_err(|_| "INFRAI_USER_ID must identify an existing user in your project")?;
    let client = InfraiClient::from_env()?;
    let service = ExperimentService::new(client, "nonprofit-message-bucket");

    let input = NonprofitInput {
        user_id,
        donation_cents: 5_000,
        volunteer_shift_id: "shift_evening".to_string(),
        campaign_id: "year-end-appeal".to_string(),
    };

    let plan = service.assign_and_report(input).await?;
    println!("user={} bucket={}", plan.user_id, plan.bucket);
    println!("receipt_template={}", plan.receipt_template);
    println!("volunteer_reminder_template={}", plan.volunteer_reminder_template);
    println!("campaign_report_format={}", plan.campaign_report_format);
    Ok(())
}
