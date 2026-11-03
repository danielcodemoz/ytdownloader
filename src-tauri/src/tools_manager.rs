use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex, RwLock};
use uuid::Uuid;

use crate::media::tools::{FFmpegJob, JobStatus};

pub struct ToolsManager {
    jobs: Arc<RwLock<HashMap<String, FFmpegJob>>>,
    progress_tx: Arc<Mutex<Option<mpsc::UnboundedSender<(String, f32)>>>>,
}

impl ToolsManager {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(RwLock::new(HashMap::new())),
            progress_tx: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn create_job(&self, operation: String, input_path: String) -> String {
        let id = Uuid::new_v4().to_string();
        let job = FFmpegJob {
            id: id.clone(),
            operation,
            status: JobStatus::Queued,
            progress: 0.0,
            input_path,
            output_path: None,
            error: None,
        };
        self.jobs.write().await.insert(id.clone(), job);
        id
    }

    pub async fn update_job_status(&self, id: &str, status: JobStatus, output_path: Option<String>, error: Option<String>) {
        if let Some(job) = self.jobs.write().await.get_mut(id) {
            job.status = status;
            job.output_path = output_path;
            job.error = error;
        }
    }

    pub async fn update_job_progress(&self, id: &str, progress: f32) {
        if let Some(job) = self.jobs.write().await.get_mut(id) {
            job.progress = progress;
            if job.status == JobStatus::Queued {
                job.status = JobStatus::Running;
            }
        }
    }

    pub async fn get_job(&self, id: &str) -> Option<FFmpegJob> {
        self.jobs.read().await.get(id).cloned()
    }

    pub async fn list_jobs(&self) -> Vec<FFmpegJob> {
        self.jobs.read().await.values().cloned().collect()
    }

    pub async fn remove_job(&self, id: &str) {
        self.jobs.write().await.remove(id);
    }

    pub fn get_progress_sender(&self) -> mpsc::UnboundedSender<(String, f32)> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let jobs = Arc::clone(&self.jobs);
        
        tokio::spawn(async move {
            while let Some((job_id, progress)) = rx.recv().await {
                if let Some(job) = jobs.write().await.get_mut(&job_id) {
                    job.progress = progress;
                    if job.status == JobStatus::Queued {
                        job.status = JobStatus::Running;
                    }
                }
            }
        });
        
        tx
    }
}
