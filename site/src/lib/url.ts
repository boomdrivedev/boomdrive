// Every path the site links to goes through here, so the site works under
// whatever base it is served from: GitHub Pages serves it at the root of
// boomdrive.dev.
const base = import.meta.env.BASE_URL.replace(/\/$/, "");

export const url = (path: string): string => `${base}${path}`;

// The app is another host, production's, so its links never take the
// site's base: Boomdrive's pricing and sign-up are the app's pages
// (each-products-site-holds-no-price-and-the-cloud-serves-its-pricing).
const appHost = "https://app.boomdrive.dev";

export const app = (path: string): string => `${appHost}${path}`;
