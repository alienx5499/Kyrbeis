import { ART, type ArtName } from "@kyrbeis/console-kit";
import Image from "next/image";

export interface ArtImageProps {
  name: ArtName;
  sizes: string;
  className?: string;
  /** Load at once instead of lazily; only for the first picture a visitor sees. */
  preload?: boolean;
}

/** Every picture goes through next/image with its real size and alt text (D15.4, D15.5). */
export function ArtImage({ name, sizes, className, preload = false }: ArtImageProps) {
  const art = ART[name];
  return (
    <Image
      src={`/art/${art.file}`}
      width={art.width}
      height={art.height}
      alt={art.alt}
      quality={95}
      sizes={sizes}
      className={className}
      preload={preload}
    />
  );
}
