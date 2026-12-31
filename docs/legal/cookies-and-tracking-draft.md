# Cookies and tracking — implementation checklist

**DRAFT — NOT A USER-FACING COOKIE NOTICE.** Do not publish a claim that the website is cookie-free until the production deployment has been tested.

## 1. Audit the deployed website

Inspect first-party code, server-side behavior, third-party embeds, fonts, analytics, error reporting and hosting integrations. Include cookies, local storage, pixels, device fingerprinting and similar technologies.

For every item, record its name/provider, purpose, category, first- or third-party status, duration, data collected, recipients, transfer locations, whether it is strictly necessary, and the legal basis/consent requirement.

## 2. Consent behavior

Where consent is required for non-essential technologies:

- Do not set or read them before consent.
- Offer clear accept and reject choices. Refusal must not be hidden or materially harder than acceptance.
- Use granular choices by purpose where appropriate.
- Do not use pre-ticked boxes, implied consent or continued browsing as consent.
- Allow users to withdraw or change their choice as easily as they gave it.
- Store evidence of the consent choice where appropriate.
- Do not condition access to ordinary public documentation on optional tracking consent.

Strictly necessary technologies may be treated differently, but users must still receive clear information about them.

## 3. User-facing notice

Once the audit is complete, publish a notice describing the actual technologies, purposes, providers, duration, data recipients and how consent can be changed. Keep it synchronized with the live site.

## 4. Acceptance tests

- [ ] Fresh browser session: no non-essential tracker before consent.
- [ ] Reject all: optional trackers remain disabled.
- [ ] Accept selected purposes: only selected technologies activate.
- [ ] Withdraw consent: optional technologies stop where technically possible.
- [ ] Preference persists according to the documented retention.
- [ ] No hidden tracking through embedded content or third-party scripts.
- [ ] Notice matches observed production behavior.
