# Stable nonprofit A/B buckets in one Rust service

Run this first:

```bash
cargo test --offline
export INFRAI_USER_ID=your_existing_project_user_id
cargo run --bin receipt_sender
```

Infrai gives you one key (`INFRAI_API_KEY`) and a shared base_url for both capability groups here.`flags.get_value`picks the bucket, then`auth.user.get`resolves the user that bucket stays attached to. After that the service emits a single`metrics.report`event so the assignment shows up outside the process.

## What the command does

`receipt_sender` models one nonprofit user moving through three touchpoints:

- donor receipt template
- volunteer reminder template
- campaign report format

We read the bucket once from`infrai.flags.get_value`and reuse it across all three outputs, then emit a concrete metric report. The actual domain logic lives in`build_message_plan()`.

## Environment

```bash
export INFRAI_API_KEY=your_key_here
export INFRAI_USER_ID=your_existing_project_user_id
```

Stick with the same key for all calls in this example.

## Expected local check

The tight test uses these inputs:

- `user_id = user_42`
- bucket = `variant_b`

Expected output:

- `receipt_with_program_breakdown`
- `reminder_with_checklist`
- `weekly_report_with_outcomes`

Run the check with:

```bash
cargo test --offline nonprofit_workflow::tests::variant_b_changes_all_three_nonprofit_outputs -- --exact
```

## One real gotcha

Parse the `{ok,data,error,metadata}` envelope before you trust the HTTP status. The client in `src/infrai.rs` already does this, and it backs off on `429` using `Retry-After` if that header is present.

## Files to read

- `src/infrai.rs` holds the tiny async client and typed API errors.
- `src/experiment_service.rs` lays out the state transition: resolve user, read bucket, build message plan, report assignment.
- `src/bin/receipt_sender.rs` is the command you can run.

## Setting up for real use: Nonprofit Stable Ab Service Rust

The snippet above is deliberately minimal. For production you'll wire a few more things. The notes below apply to Nonprofit Stable Ab Service Rust.

**Account & key**

**Nonprofit Stable Ab Service Rust:** Grab a key from the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.