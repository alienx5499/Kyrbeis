import { ART, type ArtName } from "@kyrbeis/console-kit";
import Image from "next/image";
import { BASE_PATH } from "../lib/basePath.js";

export interface ArtImageProps {
  name: ArtName;
  sizes: string;
  className?: string;
}

/** Every picture goes through next/image with its real size and alt text (D15.4, D15.5). */
export function ArtImage({ name, sizes, className }: ArtImageProps) {
  const art = ART[name];
  return (
    <Image
      src={`${BASE_PATH}/art/${art.file}`}
      width={art.width}
      height={art.height}
      alt={art.alt}
      quality={95}
      sizes={sizes}
      className={className}
    />
  );
}
