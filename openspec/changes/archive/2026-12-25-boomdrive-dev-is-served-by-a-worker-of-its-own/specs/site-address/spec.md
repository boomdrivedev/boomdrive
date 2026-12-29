# Spec Delta

## REMOVED Requirements

### Requirement: The site's address is a moon project of its own

**Reason**: The project `site-address` goes with the program.

**Migration**: None. Nothing of the project is left to check or install.

### Requirement: The program's packages are installed with no network

**Reason**: The project `site-address` goes with the program.

**Migration**: None. Nothing of the project is left to check or install.

### Requirement: The project's files are the tree's formatters'

**Reason**: The project `site-address` goes with the program.

**Migration**: None. Nothing of the project is left to check or install.

### Requirement: The program declares the apex's and www's records

**Reason**: Cloudflare writes the records of the Worker's custom domains, so the program that declared GitHub's records and the Pages site's domain goes (`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@b3ed5bb15f6f`).

**Migration**: `site/wrangler.jsonc` names the two domains (the `site` spec's "The site's Worker holds the apex and www").

### Requirement: The program sets the Pages site's custom domain

**Reason**: The Worker needs no custom domain of a Pages site, and no call to GitHub's Pages API is made.

**Migration**: `site/wrangler.jsonc` names the two domains (the `site` spec's "The site's Worker holds the apex and www").

### Requirement: HTTPS is enforced once GitHub's certificate is approved

**Reason**: The Worker needs no custom domain of a Pages site, and no call to GitHub's Pages API is made.

**Migration**: `site/wrangler.jsonc` names the two domains (the `site` spec's "The site's Worker holds the apex and www").

### Requirement: The resource finds its domain again and removes it

**Reason**: The Worker needs no custom domain of a Pages site, and no call to GitHub's Pages API is made.

**Migration**: `site/wrangler.jsonc` names the two domains (the `site` spec's "The site's Worker holds the apex and www").

### Requirement: GitHub's refusals name the call and never the token

**Reason**: The Worker needs no custom domain of a Pages site, and no call to GitHub's Pages API is made.

**Migration**: `site/wrangler.jsonc` names the two domains (the `site` spec's "The site's Worker holds the apex and www").

### Requirement: The apply is the user's alone

**Reason**: No person applies the site's address, since timber deploys the Worker in its own job.

**Migration**: timber's apply of `installations.site.live` deploys the Worker (the `site` spec's "Each version of the site goes live as it lands").

### Requirement: The apply signs in by the user's own logins

**Reason**: No person applies the site's address, since timber deploys the Worker in its own job.

**Migration**: timber's apply of `installations.site.live` deploys the Worker (the `site` spec's "Each version of the site goes live as it lands").

### Requirement: The program's state is outside every tree and clone

**Reason**: The project `site-address` goes with the program.

**Migration**: None. The state folder `boomdrive/site-address` under the user's state home is theirs to delete, and must not be used to destroy the stage.
