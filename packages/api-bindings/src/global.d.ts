import type { JsonValue } from "@bufbuild/protobuf";

declare global {
  interface Window {
    beluga?: { quiet?: boolean };
    belugaRequest?: (request: JsonValue) => Promise<unknown>;
  }
}
