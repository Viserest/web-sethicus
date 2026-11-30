
import { AutoRouter, html } from "itty-router";
import { tag } from "webutils";

export const router = AutoRouter({ base: "/bible" });

router.get("/", (req, env, ctx) => {
	return html("<!DOCTYPE html>" + tag("html", {},
		tag("head", {},
			tag("title", {}, "Bible | Sethicus"),
		),
		tag("body", {},
			tag("h1", {}, "THE HOLY BIBLE"),
		),
	));
});
