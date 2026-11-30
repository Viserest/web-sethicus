/// <reference types="@types/web" />

import { Err, Ok, Result } from "webutils";

function wrapSelection(className: string) {
	if (!editor) {
		console.error("Editor not found.");
		return;
	}

  const selection = window.getSelection();
  if (!selection || selection.isCollapsed) return;

  // Selection must be inside of editor
  const isInside = (node: Node | null) =>
    node && editor.contains(node.nodeType === Node.ELEMENT_NODE ? node : node.parentNode);
  if (!isInside(selection.anchorNode) || !isInside(selection.focusNode)) return;

  const range = selection.getRangeAt(0);

  // Check if the selection is already inside a span with the target class
  const parentSpan = range.startContainer.parentNode!.closest('span');
  if (parentSpan && parentSpan.classList.contains(className)) {
    // Remove only the target class if it exists
    parentSpan.classList.remove(className);
    return;
  }

  // If selection is already inside a span (but not with our class), unwrap it first
  const existingSpan = range.startContainer.parentNode!.closest('span');
  if (existingSpan) {
    const unwrappedContent = existingSpan.textContent;
    const textNode = document.createTextNode(unwrappedContent);
    existingSpan.replaceWith(textNode);
    range.selectNode(textNode);
  }

  // Create new span with the class
  const span = document.createElement("span");
  if (existingSpan) span.classList.add(...existingSpan.classList);
  span.classList.add(className);

  span.appendChild(range.extractContents());
  range.insertNode(span);

  // Keep the wrapped text selected
  range.selectNodeContents(span);
  selection.removeAllRanges();
  selection.addRange(range);
}

interface ToolbarOptions {
	header: [number | null][],
	font: [],
	style: ["bold" | "italic" | "underline" | "strike"][],
	color: [],
	background: [],
	list: ["numbered" | "bullet" | "check"][],
	align: ["left" | "right" | "center"][],
	script: ["sub" | "super"][],
	indent: number,
	insert: "link" | "image" | "video" | "formula",
	clean: boolean,
}

class Editor {
	private textbox: Element;
	private toolbar: Element;
	private constructor(textbox: Element, toolbar: Element) {
		this.textbox = textbox;
		this.textbox.setAttribute("contenteditable", "true");
		this.textbox.setAttribute("aria-multiline", "true");
		this.textbox.setAttribute("spellcheck", "true");

		this.toolbar = toolbar;
	}
	public new(
		textboxSelector: string,
		toolbarSelector: string,
		toolbarOptions?: ToolbarOptions[],
	): Result<Editor, string> {
		const textbox = document.querySelector(textboxSelector);
		if (!textbox) {
			return Err("Textbox selector didn't find any elements");
		}

		const toolbar = document.querySelector(toolbarSelector);
		if (!toolbar) {
			return Err("Toolbar selector didn't find any elements");
		}

		return Ok(new Editor(textbox, toolbar));
	}
}
