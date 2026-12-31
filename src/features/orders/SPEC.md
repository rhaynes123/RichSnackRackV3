# Orders

Build an order, submit it or cancel it, and look back at past orders.

| Method and path | Does |
| --- | --- |
| `GET /orders/create` | Shows an empty order |
| `POST /orders` | Starts an order with its first product |
| `GET /orders/{order}/edit` | Shows a pending order |
| `POST /orders/{order}/items` | Adds one of a product |
| `POST /orders/{order}/submission` | Submits the order |
| `POST /orders/{order}/cancellation` | Cancels the order |
| `GET /orders/{order}` | Confirms the order's status |
| `GET /orders` | Lists the user's past orders |

## Build an order

1. Opening a new order lists active products by name and stores nothing.
2. `?product={id}` selects that product.
3. The first product creates a customer called "Guest", a pending order and one item.
4. Adding a product that is already in the order raises its quantity by 1.
5. An item keeps the product's name and price from when it was first added. Adding more of it records that same name and price in the history.
6. An unknown or inactive product returns 404 and stores nothing.
7. An HTMX request gets the order markup only. Any other request is redirected to the order.

## Close an order

8. A logged-in user's submission sets the status to submitted, copies the user's details to the customer and opens the confirmation.
9. A guest's submission redirects to guest checkout and leaves the order pending.
10. Cancelling a pending order opens the confirmation with the cancelled status.
11. Every hour, pending orders older than 24 hours are cancelled.

## Any order

12. An unknown order returns 404.
13. Changing an order that isn't pending returns 400 and changes nothing.
14. Every change adds one event to `order_events`, numbered from 1 within the order, in the same transaction.
15. Changes to one order run one at a time.

## Past orders

16. The list needs a login and shows the user's submitted and completed orders, newest first.
17. Each line shows the user's newest review of the product, or a link to write one.
