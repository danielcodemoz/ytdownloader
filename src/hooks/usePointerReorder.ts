import { useCallback, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";

export function usePointerReorder(
  ids: string[],
  onReorder: (ids: string[]) => void,
) {
  const dragIdRef = useRef<string | null>(null);
  const idsRef = useRef(ids);
  const onReorderRef = useRef(onReorder);
  idsRef.current = ids;
  onReorderRef.current = onReorder;
  const [dragId, setDragId] = useState<string | null>(null);

  const startDrag = useCallback((id: string, event: ReactPointerEvent) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    dragIdRef.current = id;
    setDragId(id);
    document.body.style.userSelect = "none";
    document.body.style.cursor = "grabbing";

    const move = (moveEvent: PointerEvent) => {
      const fromId = dragIdRef.current;
      if (!fromId) return;
      const target = document
        .elementFromPoint(moveEvent.clientX, moveEvent.clientY)
        ?.closest("[data-reorder-id]");
      const targetId = target instanceof HTMLElement ? target.dataset.reorderId : undefined;
      if (!targetId || targetId === fromId) return;
      const current = idsRef.current;
      const from = current.indexOf(fromId);
      const to = current.indexOf(targetId);
      if (from < 0 || to < 0) return;
      const next = [...current];
      next.splice(from, 1);
      next.splice(to, 0, fromId);
      onReorderRef.current(next);
    };

    const end = () => {
      dragIdRef.current = null;
      setDragId(null);
      document.body.style.userSelect = "";
      document.body.style.cursor = "";
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
    };

    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  }, []);

  return { dragId, startDrag };
}
