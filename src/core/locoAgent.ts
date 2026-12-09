import * as vscode from 'vscode';
import * as cp from 'child_process';
import * as util from 'util';
import { ProviderManager } from '../providers/providerManager';
import { addHistoryEntry } from '../utils/historyStore';
import { RAGEngine, type RAGChunk } from './ragEngine';
import { JobQueue } from './jobQueue';
import { PatchManager, type PatchBackupRecord } from './patchManager';

export interface AgentTask {
  id?: string;
  task?: string;
  prompt?: string;
  context?: string;
  filePath?: string;
  code?: string;
  baseSnapshot?: string;
  signal?: vscode.CancellationToken;
  complexity?: 'simple' | 'medium' | 'complex';
  estimatedTokens?: number;
}

const MAX_STREAMED_HISTORY_BYTES = 2 * 1024 * 1024;
const STREAMED_HISTORY_TRUNCATION_MARKER = '\n\n[Response truncated in stored history at 2 MiB; live stream was not truncated.]';
const MAX_STREAMED_HISTORY_CONTENT_BYTES = MAX_STREAMED_HISTORY_BYTES - Buffer.byteLength(STREAMED_HISTORY_TRUNCATION_MARKER, 'utf8');

export class LOCOAgent {
  private readonly providerManager: ProviderManager;
  private readonly ragEngine: RAGEngine;
  private readonly jobQueue: JobQueue<AgentTask>;
  private readonly patchManager: PatchManager;
  private readonly execFile = util.promisify(cp.execFile);

  constructor(private readonly context: vscode.ExtensionContext, private readonly output: vscode.OutputChannel) {
    this.providerManager = new ProviderManager(context);
    this.ragEngine = new RAGEngine();
    this.patchManager = new PatchManager(context, output);
    const configuredConcurrency = vscode.workspace.getConfiguration('locoAgent').get<number>('maxConcurrency', 2);
    this.jobQueue = new JobQueue<AgentTask>(Math.min(16, Math.max(1, Math.floor(configuredConcurrency))));
  }

  async runTask(task: AgentTask): Promise<string> {
    const normalizedTask: AgentTask = {
      ...task,
      prompt: (task.prompt ?? task.task ?? '').trim(),
      complexity: task.complexity ?? this.inferComplexity(task.prompt ?? ''),
      estimatedTokens: task.estimatedTokens ?? Math.max(256, Math.ceil((task.prompt ?? '').length / 4))
    };

    return this.jobQueue.enqueue(normalizedTask, async (job) => {
      try {
        await addHistoryEntry(this.context, {
          id: `${Date.now()}-${Math.random().toString(16).slice(2)}`,
          role: 'user',
          text: job.prompt ?? '',
          timestamp: Date.now()
        });
      } catch {
        // history storage is optional
      }

      const plan = this.buildPlan(job);
      const workspaceContext = await this.ragEngine.retrieve(job.prompt ?? '', 5);
      const fileText = job.filePath ? await this.readFile(job.filePath) : '';
      const shellStatus = await this.executeShell('git rev-parse --show-toplevel');

      let response = await this.providerManager.generate(this.composePrompt(job, plan, workspaceContext, fileText, shellStatus), {
        complexity: job.complexity,
        estimatedTokens: job.estimatedTokens,
        context: job.context ?? 'general'
      });

      if (!response || !response.trim()) {
        response = `Plan: ${plan.join(' > ')}\nI inspected the workspace and prepared a response, but no provider text was returned.`;
      }

      try {
        await addHistoryEntry(this.context, {
          id: `${Date.now()}-${Math.random().toString(16).slice(2)}`,
          role: 'agent',
          text: historyTruncated ? `${response}${STREAMED_HISTORY_TRUNCATION_MARKER}` : response,
          timestamp: Date.now()
        });
      } catch {
        // history storage is optional
      }

      this.output.appendLine(`LOCO task completed: ${job.prompt ?? 'general request'}`);
      return response;
    });
  }

  async ask(job: AgentTask): Promise<string> {
    return this.runTask(job);
  }

  async askStream(job: AgentTask, onChunk: (chunk: string) => void): Promise<void> {
    const normalizedTask: AgentTask = {
      ...job,
      prompt: (job.prompt ?? job.task ?? '').trim(),
      complexity: job.complexity ?? this.inferComplexity(job.prompt ?? ''),
      estimatedTokens: job.estimatedTokens ?? Math.max(256, Math.ceil((job.prompt ?? '').length / 4))
    };

    await this.jobQueue.enqueue(normalizedTask, async (queuedJob) => {
      const prompt = queuedJob.prompt ?? '';
      let response = '';
      let responseBytes = 0;
      let historyTruncated = false;
      try {
        await addHistoryEntry(this.context, {
          id: `${Date.now()}-${Math.random().toString(16).slice(2)}`,
          role: 'user',
          text: prompt,
          timestamp: Date.now()
        });
      } catch { /* History storage is optional. */ }

      const plan = this.buildPlan(queuedJob);
      const workspaceContext = await this.ragEngine.retrieve(prompt, 5);
      const fileText = queuedJob.filePath ? await this.readFile(queuedJob.filePath) : '';
      const shellStatus = await this.executeShell('git rev-parse --show-toplevel');
      const fullPrompt = this.composePrompt(queuedJob, plan, workspaceContext, fileText, shellStatus);

      await this.providerManager.generateStream(fullPrompt, chunk => {
        if (!historyTruncated) {
          const chunkBytes = Buffer.from(chunk, 'utf8');
          const remainingBytes = MAX_STREAMED_HISTORY_CONTENT_BYTES - responseBytes;
          if (chunkBytes.length <= remainingBytes) {
            response += chunk;
            responseBytes += chunkBytes.length;
          } else {
            if (remainingBytes > 0) {
              let prefix = chunkBytes.subarray(0, remainingBytes).toString('utf8');
              while (Buffer.byteLength(prefix, 'utf8') > remainingBytes) {
                prefix = prefix.slice(0, -1);
              }
              response += prefix;
              responseBytes += Buffer.byteLength(prefix, 'utf8');
            }
            historyTruncated = true;
          }
        }
        onChunk(chunk);
      }, {
        complexity: queuedJob.complexity,
        estimatedTokens: queuedJob.estimatedTokens,
        context: queuedJob.context ?? 'general'
      });

      if (!response.trim()) throw new Error('The selected provider completed without returning response text.');
      try {
        await addHistoryEntry(this.context, {
          id: `${Date.now()}-${Math.random().toString(16).slice(2)}`,
          role: 'agent',
          text: response,
          timestamp: Date.now()
        });
      } catch { /* History storage is optional. */ }
      this.output.appendLine(`LOCO streaming task completed: ${prompt || 'general request'}`);
    });
  }

  async readFile(filePath: string): Promise<string> {
    try {
      const uri = vscode.Uri.file(filePath);
      const content = await vscode.workspace.fs.readFile(uri);
      return Buffer.from(content).toString('utf8');
    } catch {
      return '';
    }
  }

  async executeShell(command: string): Promise<string> {
    const allowedCommands: Record<string, string[]> = {
      'git rev-parse --show-toplevel': ['rev-parse', '--show-toplevel'],
      'git status --short --branch': ['status', '--short', '--branch']
    };
    const args = allowedCommands[command.trim()];
    if (!args) {
      throw new Error('Shell execution is restricted to approved, read-only Git status commands.');
    }
    const cwd = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
    if (!cwd) return 'No workspace folder is open.';

    try {
      const { stdout } = await this.execFile('git', args, { cwd, timeout: 5000, windowsHide: true, maxBuffer: 1024 * 1024 });
      return stdout.trim();
    } catch (error) {
      return `Git status unavailable: ${String(error instanceof Error ? error.message : error)}`;
    }
  }

  async applyPatch(filePath: string, patch: string, baseSnapshot?: string): Promise<string> {
    return this.patchManager.previewAndApply(filePath, patch, baseSnapshot);
  }

  getPatchBackups(): PatchBackupRecord[] {
    return this.patchManager.getBackups();
  }

  async restorePatchBackup(backupId: string): Promise<string> {
    return this.patchManager.restoreBackup(backupId);
  }

  private buildPlan(job: AgentTask): string[] {
    const task = job.prompt ?? job.task ?? 'General coding task';
    const plan = ['Inspect workspace', 'Gather relevant snippets', 'Reason about the task'];
    if (task.toLowerCase().includes('fix')) plan.push('Patch the root cause');
    if (task.toLowerCase().includes('refactor') || task.toLowerCase().includes('improve')) plan.push('Simplify implementation');
    if (task.toLowerCase().includes('write') || task.toLowerCase().includes('create')) plan.push('Draft new implementation');
    plan.push('Finish with a concise answer');
    return plan;
  }

  private composePrompt(
    job: AgentTask,
    plan: string[],
    relevance: RAGChunk[],
    fileText: string,
    shellStatus: string
  ): string {
    const query = job.prompt ?? job.task ?? 'General coding task';
    const workspaceSnippet = relevance.length
      ? relevance.map(item => `[${item.path}]\n${item.text}`).join('\n\n')
      : 'No workspace snippet was retrieved.';

    return [
      'You are LOCO, a production-focused coding assistant.',
      'Follow this plan: ' + plan.join(' -> '),
      '',
      'Task:',
      query,
      '',
      'Workspace context:',
      workspaceSnippet,
      '',
      'Current file contents:',
      fileText || 'No file content is available yet.',
      '',
      'Project status:',
      shellStatus || 'Project root could not be resolved.',
      '',
      'Respond with a useful, actionable answer or code patch.'
    ].join('\n');
  }

  private inferComplexity(input: string): 'simple' | 'medium' | 'complex' {
    const text = input.toLowerCase();
    if (/(refactor|rewrite|architecture|debug|root cause|migration|optimize)/.test(text)) {
      return 'complex';
    }
    if (/(fix|implement|add|update|review)/.test(text)) {
      return 'medium';
    }
    return 'simple';
  }

  getProviderManager(): ProviderManager {
    return this.providerManager;
  }
}
