/* The picture beside a suggestion, by what it is. Drawn here and not as a
 * component: the list belongs to CodeMirror, outside React. */

/** The strokes of each sort, on a square of 16. */
function strokes(sort: string): string {
  switch (sort) {
    case "method":
    case "function":
      return "M8 1.8 13.4 4.6v6.2L8 13.9l-5.4-3.1V4.6zM2.8 4.8 8 7.6l5.2-2.8M8 7.6v6";
    case "variable":
    case "property":
      return "M4.5 3.5H2v9h2.5M11.5 3.5H14v9h-2.5M8 5.4l2.8 1.4v2.6L8 10.8 5.2 9.4V6.8zM5.3 6.9 8 8.2l2.7-1.3";
    case "constant":
      return "M2.5 3.5h11v9h-11zM5 6.5h6M5 9.5h6";
    case "keyword":
      return "M2 4.5h5M9.5 4.5H14M2 8h8M12.5 8H14M2 11.5h3M7.5 11.5H14";
    case "class":
    case "type":
      return "M8 2.2 13.8 8 8 13.8 2.2 8zM8 5.4 10.6 8 8 10.6 5.4 8z";
    case "value":
    case "enum":
      return "M2.5 3.5h11v9h-11zM5 8h6";
    case "colour":
      return "M8 2.5c2.6 3 4 5 4 7a4 4 0 0 1-8 0c0-2 1.4-4 4-7z";
    case "file":
      return "M4 2.2h5l3 3v8.6H4zM9 2.2v3h3";
    case "page":
      return "M3.5 2.2h9v11.6h-9zM6 5.5h4M6 8h4M6 10.5h2.5";
    case "heading":
    case "tag":
      return "M6.4 2.5 5 13.5M11 2.5 9.6 13.5M2.8 5.8h11M2.2 10.2h11";
    default:
      return "M2.5 11.8 5.2 4l2.7 7.8M3.4 9.4H7M10 4v7.8M10 8.6a2 1.7 0 1 1 0 2.2";
  }
}

export function suggestionIcon(sort = "text"): SVGSVGElement {
  const space = "http://www.w3.org/2000/svg";
  const icon = document.createElementNS(space, "svg");
  icon.setAttribute("viewBox", "0 0 16 16");
  icon.setAttribute("class", "cm-suggestion-icon");
  icon.setAttribute("aria-hidden", "true");
  icon.dataset.sort = sort;
  const path = icon.appendChild(document.createElementNS(space, "path"));
  for (const [name, value] of Object.entries({ d: strokes(sort), fill: "none", stroke: "currentColor", "stroke-width": "1.2", "stroke-linejoin": "round" })) {
    path.setAttribute(name, value);
  }
  return icon;
}
