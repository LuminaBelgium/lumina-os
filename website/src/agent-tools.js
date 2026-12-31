const documentation = [
  { title: 'À propos', url: '/guides/about/' },
  { title: 'Contact', url: '/guides/contact/' },
  { title: 'Vision', url: '/guides/vision/' },
  { title: 'Architecture', url: '/guides/architecture/' },
  { title: 'Sécurité', url: '/guides/security/' },
  { title: 'Feuille de route', url: '/guides/roadmap/' },
  { title: 'État des fonctionnalités', url: '/guides/feature-status/' },
  { title: 'Guide contributeur', url: '/guides/getting-started/' },
  { title: 'Informations légales', url: '/guides/legal-status/' },
];

const modelContext = document.modelContext || navigator.modelContext;

if (modelContext?.registerTool) {
  const tools = [
    {
      name: 'get_lumina_project_overview',
      description: 'Returns verified public information about the Lumina OS project and its current development status.',
      inputSchema: { type: 'object', properties: {}, additionalProperties: false },
      annotations: { readOnlyHint: true, destructiveHint: false },
      execute: () => ({
        name: 'Lumina OS',
        description: 'Independent open-source operating system project.',
        repository: 'https://github.com/LuminaBelgium/lumina-os',
        architecture: 'Hybrid microkernel design target',
        firstTarget: 'x86_64 with UEFI',
        status: {
          documentation: 'available',
          rustKernelFoundation: 'prototype in development',
          uefiBoot: 'not implemented',
          bootableKernel: false,
          publicIso: false,
          cloudServices: 'not operational',
        },
        contact: 'https://github.com/LuminaBelgium/lumina-os/issues',
      }),
    },
    {
      name: 'list_lumina_documentation',
      description: 'Lists public Lumina OS documentation pages and their canonical site paths.',
      inputSchema: { type: 'object', properties: {}, additionalProperties: false },
      annotations: { readOnlyHint: true, destructiveHint: false },
      execute: () => ({ pages: documentation }),
    },
  ];

  Promise.allSettled(tools.map((tool) => modelContext.registerTool(tool))).then((results) => {
    results.forEach((result) => {
      if (result.status === 'rejected') console.warn('Lumina WebMCP tool registration failed:', result.reason);
    });
  });
}
