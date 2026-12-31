// HTMX leaves the page as it is when a request fails, so say what went wrong.
const requestError = document.getElementById("request-error");

document.body.addEventListener("htmx:beforeRequest", () => {
    requestError.hidden = true;
});

for (const failure of ["htmx:responseError", "htmx:sendError"]) {
    document.body.addEventListener(failure, () => {
        requestError.textContent = "That didn't work. The order may have changed, so reload the page and try again.";
        requestError.hidden = false;
    });
}
