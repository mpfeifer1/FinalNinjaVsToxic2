package com.nitrome.highscore
{
   import com.nitrome.game.SimpleButton;
   import flash.events.MouseEvent;
   
   public class ClearButton extends SimpleButton
   {
      
      private var score_submit_panel:ScoreSubmitPanel;
      
      public function ClearButton()
      {
         super();
         this.score_submit_panel = parent as ScoreSubmitPanel;
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         this.score_submit_panel.clearName();
      }
   }
}

