import React, { useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";
import githubMark from "./assets/github/mark-github.svg";
import starFill from "./assets/github/star-fill.svg";

const repository = "https://github.com/SSBun/Beluga";

export function GitHubStarLink() {
  const { t } = useLanguage();
  const [opening, setOpening] = useState(false);
  const [error, setError] = useState("");
  const label = t("githubStarLink", { app: "Beluga" });

  async function openRepository(event: React.MouseEvent<HTMLAnchorElement>) {
    if (!isTauri()) return;
    event.preventDefault();
    if (opening) return;
    setOpening(true);
    setError("");
    try {
      await invoke("open_project_repository");
    } catch (cause) {
      setError(String(cause));
    } finally {
      setOpening(false);
    }
  }

  return (
    <div className="github-star-promotion">
      <a
        className="github-star-link"
        href={repository}
        target="_blank"
        rel="noopener noreferrer"
        aria-label={label}
        title={label}
        aria-disabled={opening || undefined}
        aria-busy={opening || undefined}
        onClick={(event) => void openRepository(event)}
      >
        <span className="github-star-segment">
          <span
            className="github-star-icon github-star-mark"
            aria-hidden="true"
            style={{
              maskImage: `url("${githubMark}")`,
              WebkitMaskImage: `url("${githubMark}")`,
            }}
          />
          GitHub
        </span>
        <span className="github-star-segment github-star-support">
          <span
            className="github-star-icon github-star-symbol"
            aria-hidden="true"
            style={{
              maskImage: `url("${starFill}")`,
              WebkitMaskImage: `url("${starFill}")`,
            }}
          />
          Star
        </span>
      </a>
      {error && <ErrorFeedback error={error} />}
    </div>
  );
}
