# Reviews

| Method and path | Does |
| --- | --- |
| `GET /reviews` | Lists reviews |
| `GET /reviews/create?product={id}` | Shows the form |
| `POST /reviews` | Saves a review |

1. Writing a review needs a login. Guests are sent to the login page.
2. The form names the product. An unknown product returns 404.
3. A title and a comment are required, with at most 1000 characters each. Spaces around them are removed first.
4. An invalid review isn't saved.
5. Anyone can read the list, 25 reviews a page, newest first.
6. `search` looks in titles, comments and product names.
7. `mine=1` keeps the user's own reviews. A guest sees none.
8. The website and GraphQL save reviews with the same function, `reviews::write`.
9. The author is shown as the part of the email before the `@`.
