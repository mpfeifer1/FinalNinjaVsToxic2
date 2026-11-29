package com.nitrome.highscore
{
   import com.nitrome.game.SimpleButton;
   import flash.events.MouseEvent;
   
   public class SubmitButton extends SimpleButton
   {
      
      private var pressed:Boolean = false;
      
      private var score_submit_panel:ScoreSubmitPanel;
      
      private var disabled:Boolean = true;
      
      public function SubmitButton()
      {
         super();
         gotoAndStop("_up");
         this.score_submit_panel = parent as ScoreSubmitPanel;
      }
      
      public function enable() : void
      {
         this.disabled = false;
         useHandCursor = true;
         buttonMode = true;
         this.updateGraphic();
      }
      
      public function disable() : void
      {
         this.disabled = true;
         useHandCursor = false;
         buttonMode = false;
         this.updateGraphic();
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         if(this.disabled)
         {
            gotoAndStop("_up");
         }
         else if(!this.pressed)
         {
            this.score_submit_panel.submitScore();
            this.pressed = true;
         }
      }
      
      override protected function updateGraphic() : void
      {
         if(!over || this.disabled)
         {
            gotoAndStop("_up");
         }
         else
         {
            gotoAndStop("_over");
         }
      }
   }
}

