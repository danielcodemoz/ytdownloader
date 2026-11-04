import { Download } from "lucide-react";

export function AppLogo({ size = 28 }: { size?: number }) {
  return (
    <div
      className="flex items-center justify-center rounded-md bg-gradient-to-br from-accent-hover to-accent text-white"
      style={{ width: size, height: size }}
      aria-hidden
    >
      <Download size={Math.round(size * 0.56)} strokeWidth={2.4} />
    </div>
  );
}
