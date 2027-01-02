# Admin

These pages have no login. "Known gaps" in `README.md` explains why.

## Backfill embeddings: `/admin/embeddings`

1. The page counts active products without an embedding.
2. The button embeds each of them, one at a time, from the description or, without one, the name.
3. A product that fails is reported and doesn't stop the rest.
4. The page then says how many were processed and how many failed.

## Search logs: `/admin/search-logs`

5. The list shows 25 searches a page, newest first.
6. `zero_results=1` keeps searches that found nothing. It leaves out searches that failed because embedding was unavailable.

## Sales: `/admin/sales`

7. The list shows 50 orders a page, newest first, with customer, status, items and total. Items are in the order they were added.
8. Each order lists the reviews of its products by any user.
