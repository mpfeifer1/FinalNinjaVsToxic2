package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1811")]
   public class HelpArrowButtonRight extends SimpleButton
   {
      
      public function HelpArrowButtonRight()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         (parent as MovieClip).gotoAndStop((parent as MovieClip).currentFrame == (parent as MovieClip).totalFrames ? 1 : (parent as MovieClip).currentFrame + 1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

