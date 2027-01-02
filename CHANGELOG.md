# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- The first Rust version of SnackRack, ported from RichSnackRackV2: orders, guest checkout, product search, reviews, admin pages, accounts and GraphQL.
- An `order_events` history that covers submitting, cancelling and expiring.

### Changed

- See "What works differently from V2" in `README.md`.
- A GraphQL request can run at most 4 product searches.

### Fixed

- The home page, the sales page and GraphQL's `order` could list an order's items in a different order from the order page.
- Adding more of a product after its price changed recorded the new price in the order's history, while the order charged the old one.
- GraphQL saved reviews without removing the spaces around the title and comment. It now shares the website's rules.
