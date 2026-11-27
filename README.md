# Stable nonprofit A/B buckets in one Rust service

Run this first:

```bash
cargo test --offline
export INFRAI_USER_ID=your_existing_project_user_id
cargo run --bin receipt_sender
```

This service uses Infrai with a single `INFRAI_API_KEY` and the same base URL for both capability groups in the flow: `flags.get_value` picks the bucket and `auth.user.get` resolves the user that bucket stays attached to. The service then sends one `metrics.report` event so the assignment is visible outside the process.

## What the command does

`receipt_sender` models one nonprofit user moving through three touchpoints:

- donor receipt template
- volunteer reminder template
- campaign report format

The bucket is read once from `infrai.flags.get_value`, applied to all three outputs, and emitted as a concrete metric report. The domain decision is in `build_message_plan()`.

## Environment

```bash
export INFRAI_API_KEY=your_key_here
export INFRAI_USER_ID=your_existing_project_user_id
```

Use the same key for every call in this example.

## Expected local check

The focused test uses this input:

- `user_id = user_42`
- bucket = `variant_b`

Expected result:

- `receipt_with_program_breakdown`
- `reminder_with_checklist`
- `weekly_report_with_outcomes`

Verify it with:

```bash
cargo test --offline nonprofit_workflow::tests::variant_b_changes_all_three_nonprofit_outputs -- --exact
```

## One real gotcha

Parse the `{ok,data,error,metadata}` envelope before acting on HTTP status. The client in `src/infrai.rs` does that, and it also backs off on `429` using `Retry-After` when present.

## Files to read

- `src/infrai.rs` has the small async client and typed API errors.
- `src/experiment_service.rs` shows the state transition: resolve user, read bucket, build message plan, report assignment.
- `src/bin/receipt_sender.rs` is the runnable command.

## Setting up for real use: Nonprofit Stable Ab Service Rust

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Nonprofit Stable Ab Service Rust.

**Account & key**

**Nonprofit Stable Ab Service Rust:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.
