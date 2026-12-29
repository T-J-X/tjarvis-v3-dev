import styles from "./brand.module.css";

// This is the original TJ orbit from the standalone console, including its two speeds.
export function BrandOrbit() {
  return (
    <span className={styles.core} aria-hidden="true">
      <span className={styles.orbit}>
        <span className={styles.comet}><span className={styles.tail} /></span>
      </span>
      <span className={styles.slow} />
      <span className={styles.glyph}>TJ</span>
    </span>
  );
}

export function BrandIdentity({ guildName }: { guildName: string }) {
  return (
    <span className={styles.identity}>
      <BrandOrbit />
      <span className={styles.text}>
        <strong><span className={styles.word}>TJARVIS</span> V3</strong>
        <small dir="auto" title={guildName}>{guildName}</small>
      </span>
    </span>
  );
}
