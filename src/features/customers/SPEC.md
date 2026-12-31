# Guest checkout

`GET` and `POST /orders/{order}/customer` ask who an order is for.

1. The page offers login, registration and a guest form.
2. After login or registration, the user returns to the order.
3. A name, a valid email and a phone number are required, with at most 800 characters each.
4. An invalid form shows its errors and leaves the order pending.
5. A valid form saves the details and submits the order. The customer stays a guest.
6. An unknown order returns 404. An order that isn't pending returns 400.
