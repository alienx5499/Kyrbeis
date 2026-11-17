import { Button, Card, Plate } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";

export interface AppCardProps {
  title: string;
  line: string;
  image: ReactNode;
  caption: string;
  url: string | null;
}

/** One app: Plate, one line, and a link, or "not deployed yet" with no link (D13.3, D13.6). */
export function AppCard({ title, line, image, caption, url }: AppCardProps) {
  return (
    <Card>
      <h3>{title}</h3>
      <Plate caption={caption}>{image}</Plate>
      <p>{line}</p>
      {url === null ? (
        <p className="kk-note">not deployed yet</p>
      ) : (
        <Button href={url} variant="secondary">
          Open {title}
        </Button>
      )}
    </Card>
  );
}
