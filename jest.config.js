module.exports = {
  preset: 'ts-jest',
  testEnvironment: 'node',
  roots: ['<rootDir>/src', '<rootDir>/contracts/examples'],
  testPathIgnorePatterns: ['/node_modules/', 'mockVscode'],
  moduleNameMapper: {
    '^vscode$': '<rootDir>/src/__tests__/mockVscode.ts'
  }
};
