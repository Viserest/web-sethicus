import { AutoRouter, html } from "itty-router";
import { tag } from "webutils";

export const router = AutoRouter({ base: "/notes" });

router.get("/notes", (req, env, ctx) => {
	return html("<!DOCTYPE html>" + tag("html", {},
		tag("head", {},
			tag("title", {}, "Notes | Sethicus"),
			tag("link", { "rel": "stylesheet", "href": "/css/normalize.css" }),
			tag("styles", {}, ``
			),
		),
		tag("body", {},
			tag("div", { "id": "editor-toolbar" }),
			tag("div", { "id": "editor" },
				tag("p", {}, "Type something here..."),
			),
			tag("script", { "src": "/js/editor.js" }),
		),
	));
});

router.get("/notes-quill", (req, env, ctx) => {
	return html("<!DOCTYPE html>" + tag("html", {},
		tag("head", {},
			tag("title", {}, "Notes | Sethicus"),
			tag("link", { "rel": "stylesheet", "href": "https://cdn.jsdelivr.net/npm/quill@2.0.3/dist/quill.snow.css" }),
		),
		tag("body", {},
			tag("div", { "id": "editor" },
				tag("p", {}, "Type something here..."),
			),
			tag("script", { "src": "https://cdn.jsdelivr.net/npm/quill@2.0.3/dist/quill.js" }),
			tag("script", {}, `
const toolbarOptions = [
  [{ 'header': [1, 2, 3, 4, 5, 6, false] }],
  [{ 'font': [] }],
  ['bold', 'italic', 'underline', 'strike'],
  [{ 'color': [] }, { 'background': [] }],
  [{ 'list': 'ordered'}, { 'list': 'bullet' }, { 'list': 'check' }],
  [{ 'align': [] }],
  [{ 'script': 'sub'}, { 'script': 'super' }],
  [{ 'indent': '-1'}, { 'indent': '+1' }],
  ['blockquote', 'code-block'],
  ['link', 'image', 'video', 'formula'],
  ['clean']
];
const quill = new Quill('#editor', { modules: { toolbar: toolbarOptions }, theme: 'snow' });`
			),
		),
	));
});
