# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- The first Rust version of SnackRack, ported from RichSnackRackV2: orders, guest checkout, product search, reviews, admin pages, accounts and GraphQL.
- An `order_events` history that covers submitting, cancelling and expiring.

### Changed

- See "What works differently from V2" in `README.md`.
- A GraphQL request can run at most 4 product searches.
- Changing a closed order returns 409 instead of 400. Errors 400, 401, 403, 404 and 409 each have a page that says what to do next.

### Fixed

- The home page, the sales page and GraphQL's `order` could list an order's items in a different order from the order page.
- Adding more of a product after its price changed recorded the new price in the order's history, while the order charged the old one.
- GraphQL saved reviews without removing the spaces around the title and comment. It now shares the website's rules.
- Unknown URLs showed the framework's plain page instead of the site's.
