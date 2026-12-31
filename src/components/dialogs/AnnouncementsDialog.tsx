import {
  Alert,
  Box,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  Typography,
} from '@mui/material';
import type { AlertColor } from '@mui/material/Alert';
import type { Announcement } from '../../services/api';
import { CloseIcon } from '../Icons';

interface AnnouncementsDialogProps {
  open: boolean;
  announcements: Announcement[];
  onClose: () => void;
}

function getAnnouncementSeverity(priority: Announcement['priority']): AlertColor {
  if (priority === 'urgent') return 'error';
  if (priority === 'high') return 'warning';
  if (priority === 'low') return 'info';
  return 'success';
}

export function AnnouncementsDialog({
  open,
  announcements,
  onClose,
}: AnnouncementsDialogProps) {
  return (
    <Dialog open={open} onClose={onClose} maxWidth="sm" fullWidth>
      <DialogTitle>
        <Box display="flex" justifyContent="space-between" alignItems="center">
          <span>公告</span>
          <button type="button" className="fa-icon-btn" aria-label="关闭" onClick={onClose}>
            <CloseIcon />
          </button>
        </Box>
      </DialogTitle>
      <DialogContent dividers>
        {announcements.length === 0 && (
          <Typography variant="body2" color="text.secondary">
            暂无公告
          </Typography>
        )}
        {announcements.map((announcement) => (
          <Alert
            key={announcement.id}
            severity={getAnnouncementSeverity(announcement.priority)}
            variant="outlined"
            sx={{ mb: 1.5 }}
          >
            <Typography variant="subtitle2" fontWeight={600}>
              {announcement.title}
            </Typography>
            <Typography variant="body2" sx={{ whiteSpace: 'pre-line', mt: 0.5, fontSize: '0.8rem' }}>
              {announcement.content}
            </Typography>
            <Typography variant="caption" color="text.secondary" sx={{ mt: 0.8, display: 'block' }}>
              发布时间：{new Date(announcement.created_at).toLocaleDateString('zh-CN')}
            </Typography>
          </Alert>
        ))}
      </DialogContent>
      <DialogActions>
        <Button size="small" onClick={onClose}>
          关闭
        </Button>
      </DialogActions>
    </Dialog>
  );
}
