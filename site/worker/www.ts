// Runs before the site's files, so www.boomdrive.dev and http lead to the same
// page at https://boomdrive.dev
// (boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app).
interface Env {
  ASSETS: { fetch(request: Request): Promise<Response> };
}

export default {
  fetch(request: Request, env: Env): Response | Promise<Response> {
    const url = new URL(request.url);
    if (url.hostname === "www.boomdrive.dev" || url.protocol === "http:") {
      url.hostname = "boomdrive.dev";
      url.protocol = "https:";
      return Response.redirect(url.href, 301);
    }
    return env.ASSETS.fetch(request);
  },
};
