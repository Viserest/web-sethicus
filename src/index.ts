
import { errorPage } from "webutils";
import { routerHtml } from "./context";

import { router as mainRouter } from "./main/pages";
import { router as notesRouter } from  "./notes/pages";
import { router as bibleRouter } from "./bible/pages";

routerHtml.all("/*", mainRouter.fetch);
routerHtml.all("/notes/*", notesRouter.fetch);
routerHtml.all("/bible/*", bibleRouter.fetch);

export const X_OPTIONS = {
	// urls
	BASE_URL: "https://sethicus.com/",
	BASE_WWW_URL: "https://www.sethicus.com/",
	// information
	DESCRIPTION: "Seth Cooper pursuing a Bachelor of Science in Cybersecurity from Kansas State University",
	PHOTO_FAVICON: "./images/favicon.png",
	PHOTO_FAVICON_APPLE: "./images/favicon-apple.png",
};

export default {
	async fetch(req, env, ctx) {
		try {
			return await (routerHtml).fetch(req, env, ctx);
		} catch (err) {
			console.error(err);
			try {
				return errorPage(500, req);
			} catch (err2) {
				console.error(err2);
				return new Response("Internal server error", { status: 500 });
			}
		}
	},
} satisfies ExportedHandler<Env>;
