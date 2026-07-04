<script lang="ts">
  let { size = 22 }: { size?: number } = $props();
</script>

<!-- A dustpan seen from the front, with three layers in it. -->
<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
  <path d="M16 2.5v9" stroke="currentColor" stroke-width="4.4" stroke-linecap="round" />
  <clipPath id="pan"><path d="M6.5 11h19l4 18.5h-27z" /></clipPath>
  <g clip-path="url(#pan)">
    <path d="M0 10h32v22H0z" fill="currentColor" />
    <path d="M0 17.4c5-2 9 1.4 15 .2s9-2 17 0v3.6c-7-1.8-11 .8-17 .8S5 19.6 0 21.4z" fill="var(--paper)" />
    <path d="M0 24.4c6-1.6 9 1.2 16 .6s10-1.4 16-.2V32H0z" fill="var(--tape)" />
  </g>
</svg>
