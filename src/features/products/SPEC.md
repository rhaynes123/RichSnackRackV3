# Products

`GET /products?search={text}` lists the menu.

1. A blank search lists every active product by name and logs nothing.
2. A search first looks for the text in names and descriptions. Case doesn't matter, and `%` and `_` are plain characters.
3. When text matches, Ollama isn't called.
4. When no text matches, the search is embedded. The 10 nearest products with a cosine distance below 0.3 are listed, nearest first.
5. When embedding fails, the page shows no products and says that semantic search is unavailable.
6. Inactive products never appear.
7. Every search that isn't blank adds one row to `search_logs`, with its kind, counts, best distance and user.
8. A failure to log is reported and doesn't change the page.
9. A GraphQL request can run at most 4 searches.
