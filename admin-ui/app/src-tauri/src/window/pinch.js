// Two fingers on a Linux touchpad, told to the page as browsers tell it: a
// wheel with Ctrl held, over what is under the pointer. The page zooms what
// it likes for it; one it makes nothing of changes nothing.
(x, y, grown) => {
  const at = document.elementFromPoint(x, y) ?? document.documentElement;
  const turned = { deltaY: -100 * Math.log(grown), ctrlKey: true, clientX: x, clientY: y };
  at.dispatchEvent(new WheelEvent("wheel", { ...turned, bubbles: true, cancelable: true, composed: true, view: window }));
};
